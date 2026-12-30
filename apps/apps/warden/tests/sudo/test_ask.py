import os
import signal
import subprocess
import sys
from pathlib import Path

import pytest

from apps.apps.warden.sudo.ask import program, reason, said_no, shown, wants_terminal

ASK = Path(__file__).resolve().parents[2] / "sudo/ask.py"
FAKE_SUDO = f"""
import os, signal, subprocess, sys
signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGINT, signal.SIGQUIT])
if sys.argv[1] != "0":
    os.kill(os.getpid(), int(sys.argv[1]))
raise SystemExit(subprocess.run([sys.executable, "-IS", {str(ASK)!r}, "stopped"]).returncode)
"""


def _stopped(pressed: int) -> bool:
    command = [sys.executable, "-c", FAKE_SUDO, str(pressed)]
    return subprocess.run(command, check=False).returncode == 0


def test_ctrl_c_while_sudo_waits_is_noticed() -> None:
    assert _stopped(signal.SIGINT)
    assert _stopped(signal.SIGQUIT)


def test_sudo_left_alone_goes_on_to_the_terminal() -> None:
    assert not _stopped(0)


def test_only_a_no_to_this_very_sudo_stops_it(tmp_path: Path) -> None:
    note = tmp_path / "warden.refused"
    assert not said_no(note, "42 9000")

    note.write_text("42 9000")
    assert said_no(note, "42 9000")
    assert not said_no(note, "42 9001")
    assert not said_no(note, "4 9000")


def test_planted_note_neither_stops_nor_hangs_sudo(tmp_path: Path) -> None:
    pipe = tmp_path / "pipe"
    os.mkfifo(pipe)
    assert not said_no(pipe, "42 9000")

    link = tmp_path / "link"
    link.symlink_to("/dev/zero")
    assert not said_no(link, "42 9000")


def test_box_shows_the_command_as_typed() -> None:
    assert shown(["/usr/bin/sudo", "-u", "bob", "ls", "a b"]) == "sudo -u bob ls 'a b'"
    assert shown(["sudoedit", "/etc/hosts"]) == "sudoedit /etc/hosts"


def test_command_cannot_hide_behind_its_name_or_odd_letters() -> None:
    assert shown(["harmless", "rm"]) == "sudo rm"
    assert shown(["sudo", "ls\u202e\n\x1b[2J"]) == "sudo 'ls???[2J'"


def test_huge_command_keeps_its_start_and_its_end() -> None:
    line = shown(["sudo", "sh", "-c", "echo " + "a" * 9000 + "; rm -rf /"])
    assert line.startswith("sudo sh -c 'echo aaa") and line.endswith("; rm -rf /'")
    assert len(line) == 2005


@pytest.mark.parametrize(
    "option", ["-S", "-A", "-n", "-kS", "--stdin", "--askpass", "A=1 -n"]
)
def test_password_from_elsewhere_skips_the_box(option: str) -> None:
    assert wants_terminal(["sudo", *option.split(), "ls"])


@pytest.mark.parametrize(
    "words",
    [
        ["ls", "-S"],
        ["-u", "-S", "ls"],
        ["-v"],
        ["--preserve-env=PATH", "ls", "-A"],
        ["-E", "--", "sort", "-n"],
    ],
)
def test_options_of_the_command_are_not_sudos(words: list[str]) -> None:
    assert not wants_terminal(["sudo", *words])


@pytest.mark.parametrize(
    ("words", "name"),
    [
        (["apt", "install", "jq"], "apt"),
        (["-u", "bob", "/usr/bin/ls"], "/usr/bin/ls"),
        (["LANG=C", "apt", "update"], "apt"),
        (["-v"], ""),
        (["-i"], ""),
        (["-e", "/etc/hosts"], "sudoedit"),
        (["A=1", "-u", "bob", "B=2", "ls", "c=3"], "ls"),
    ],
)
def test_program_is_what_sudo_runs(words: list[str], name: str) -> None:
    assert program(["sudo", *words]) == name


def test_reason_says_it_in_plain_words() -> None:
    assert reason(["sudo", "-v"]) == "To run commands as root"
    assert reason(["sudo", "-i"]) == "To open a root shell"
    assert reason(["sudo", "apt", "update"]) == "Running sudo apt update"
    assert reason(["sudo", "-u", "bob", "-i"]) == "Running sudo -u bob -i"
    assert reason(["sudo"]) == "Running sudo"
