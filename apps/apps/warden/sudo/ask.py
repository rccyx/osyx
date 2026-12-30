#!/usr/bin/python3 -IS
import getopt
import os
import pwd
import shlex
import signal
import subprocess
import sys
import time
from pathlib import Path
from typing import NamedTuple, Optional

ACTION = "org.osyx.warden.sudo"
GRANTED = 0
REFUSED = 1
NEEDS_LOGIN = 2

LET_IN = 0
ASK_IN_TERMINAL = 1

STOP_SUDO = 0
KEEP_ASKING = 1

CHECK_SECONDS = 3
BOX_SECONDS = 300
LONGEST_COMMAND = 2000

STOPS = 1 << (signal.SIGINT - 1) | 1 << (signal.SIGQUIT - 1)

OPTIONS = "Aa:BbC:c:D:Eeg:Hh:iKklNnPp:R:r:SsT:t:U:u:Vv"
LONG_OPTIONS = [
    "askpass",
    "auth-type=",
    "background",
    "bell",
    "chdir=",
    "chroot=",
    "close-from=",
    "command-timeout=",
    "edit",
    "group=",
    "help",
    "host=",
    "list",
    "login",
    "login-class=",
    "no-update",
    "non-interactive",
    "other-user=",
    "preserve-groups",
    "prompt=",
    "remove-timestamp",
    "reset-timestamp",
    "role=",
    "set-home",
    "shell",
    "stdin",
    "type=",
    "user=",
    "validate",
    "version",
]
EDIT = {"-e", "--edit"}
VALIDATE = {"-v", "--validate"}
ROOT_SHELL = {"-i", "-s", "--login", "--shell"}
TERMINAL_ONLY = {"-A", "-n", "-S", "--askpass", "--non-interactive", "--stdin"}


class Sudo(NamedTuple):
    pid: int
    handle: int
    started: str
    terminal: str


def _status(pid: int) -> dict[str, str]:
    lines = Path(f"/proc/{pid}/status").read_text(errors="replace").splitlines()
    pairs = (line.partition(":") for line in lines)
    return {name: value.strip() for name, _, value in pairs}


def _stat(pid: int) -> list[str]:
    text = Path(f"/proc/{pid}/stat").read_text(errors="replace")
    return text.rpartition(")")[2].split()


def _interrupted(pid: int) -> bool:
    status = _status(pid)
    pending = int(status["SigPnd"], 16) | int(status["ShdPnd"], 16)
    return bool(pending & STOPS)


def _parent() -> Sudo:
    pid = os.getppid()
    handle = os.pidfd_open(pid)
    stat = _stat(pid)
    if os.getppid() != pid:
        raise SystemExit("sudo is gone")
    return Sudo(pid, handle, started=stat[19], terminal=stat[4])


def _waiting(sudo: Sudo) -> bool:
    return (
        os.getppid() == sudo.pid
        and _stat(sudo.pid)[4] == sudo.terminal
        and not _interrupted(sudo.pid)
    )


def _arguments(sudo: Sudo) -> list[str]:
    line = Path(f"/proc/{sudo.pid}/cmdline").read_bytes()
    return [word.decode(errors="replace") for word in line.split(b"\0")[:-1]]


def _printable(text: str) -> str:
    return "".join(letter if letter.isprintable() else "?" for letter in text)


def shown(arguments: list[str]) -> str:
    name = "sudoedit" if arguments[0].endswith("edit") else "sudo"
    line = _printable(shlex.join([name, *arguments[1:]]))
    if len(line) > LONGEST_COMMAND:
        half = LONGEST_COMMAND // 2
        return f"{line[:half]} ... {line[-half:]}"
    return line


def _parse(arguments: list[str]) -> tuple[set[str], list[str]]:
    words = [word for word in arguments[1:] if not word.startswith("--preserve-env")]
    names: set[str] = set()
    try:
        while True:
            options, words = getopt.getopt(words, OPTIONS, LONG_OPTIONS)
            names |= {name for name, _ in options}
            if not words or "=" not in words[0]:
                return names, words
            words = words[1:]
    except getopt.GetoptError:
        return set(), []


def wants_terminal(arguments: list[str]) -> bool:
    options, _ = _parse(arguments)
    return bool(options & TERMINAL_ONLY)


def program(arguments: list[str]) -> str:
    options, command = _parse(arguments)
    if arguments[0].endswith("edit") or options & EDIT:
        return "sudoedit"
    return _printable(command[0]).replace("|", "?") if command else ""


def reason(arguments: list[str]) -> str:
    options, command = _parse(arguments)
    if not command and options and options <= VALIDATE:
        return "To run commands as root"
    if not command and options and options <= ROOT_SHELL:
        return "To open a root shell"
    return f"Running {shown(arguments)}"


def _warden_runs(uid: int) -> bool:
    for folder in Path("/proc").glob("[0-9]*"):
        try:
            status = _status(int(folder.name))
        except (FileNotFoundError, ProcessLookupError):
            continue
        if status["Name"] == "warden" and status["Uid"].split()[0] == str(uid):
            return True
    return False


def said_no(note: Path, line: str) -> bool:
    try:
        file = os.open(note, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        try:
            return os.read(file, 64) == line.encode()
        finally:
            os.close(file)
    except OSError:
        return False


def _polkit(sudo: Sudo, uid: int) -> list[str]:
    arguments = _arguments(sudo)
    return [
        "/usr/bin/pkcheck",
        "--action-id",
        ACTION,
        "--process",
        f"{sudo.pid},{sudo.started},{uid}",
        "--detail",
        "reason",
        reason(arguments),
        "--detail",
        "program",
        program(arguments),
    ]


def _answer(sudo: Sudo, question: list[str]) -> Optional[int]:
    seconds = BOX_SECONDS if "--allow-user-interaction" in question else CHECK_SECONDS
    deadline = time.monotonic() + seconds
    with subprocess.Popen(
        question, env={}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    ) as check:
        try:
            while _waiting(sudo) and time.monotonic() < deadline:
                try:
                    return check.wait(timeout=0.1)
                except subprocess.TimeoutExpired:
                    continue
            return None
        finally:
            check.kill()


def _granted(sudo: Sudo) -> bool:
    account = os.environ["PAM_USER"]
    uid = pwd.getpwnam(account).pw_uid
    if uid == 0 or account != os.environ["PAM_RUSER"]:
        return False
    if not _warden_runs(uid) or wants_terminal(_arguments(sudo)):
        return False

    question = _polkit(sudo, uid)
    if _answer(sudo, question) != NEEDS_LOGIN:
        return False
    answer = _answer(sudo, [*question, "--allow-user-interaction"])
    note = Path(f"/run/user/{uid}/warden.refused")
    if answer == REFUSED and said_no(note, f"{sudo.pid} {sudo.started}"):
        signal.pidfd_send_signal(sudo.handle, signal.SIGINT)
    return answer == GRANTED


def main() -> int:
    match sys.argv[1:]:
        case ["ask"] if os.geteuid() == 0:
            return LET_IN if _granted(_parent()) else ASK_IN_TERMINAL
        case ["stopped"]:
            return STOP_SUDO if _interrupted(os.getppid()) else KEEP_ASKING
        case _:
            return os.EX_USAGE


if __name__ == "__main__":
    raise SystemExit(main())
