import os
import signal
import stat
import subprocess
import sys
from pathlib import Path
from shutil import which
from tempfile import NamedTemporaryFile
from typing import Optional

THYX = "/usr/share/sddm/themes/thyx"
COMMAND_TIMEOUT = 5


def reload_desktop(theme: str, home: Path) -> None:
    _apply_thyx(theme)
    _sync_bootyx(home)
    for pid in (
        _run(["pgrep", "-u", str(os.getuid()), "-x", "kitty"], quiet=True) or ""
    ).split():
        _signal(int(pid))
    _run(["hyprctl", "reload"])
    _run(["makoctl", "reload"])
    _run(["ya", "emit-to", "0", "app:theme"], quiet=True)
    _apply_wallpaper(theme, home)
    if _run(["tmux", "list-sessions"], quiet=True):
        _run(["tmux", "source-file", str(home / ".tmux.conf")])
    _reload_neovim()


def signal_shells() -> None:
    rows = _run(["ps", "-u", str(os.getuid()), "-o", "pid=,pgid=,tpgid=,tty=,comm="])
    if rows is None:
        return
    for row in rows.splitlines():
        pid, pgid, foreground, tty, command = row.split(maxsplit=4)
        if tty == "?" or pgid != foreground or command not in ("zsh", "-zsh"):
            continue
        shell = int(pid)
        if shell != os.getppid() and _catches_usr1(shell):
            _signal(shell)


def _catches_usr1(pid: int) -> bool:
    try:
        status = Path(f"/proc/{pid}/status").read_text(encoding="utf-8")
    except (FileNotFoundError, ProcessLookupError):
        return False
    for line in status.splitlines():
        if line.startswith("SigCgt:"):
            return bool(int(line.split()[1], 16) & (1 << (signal.SIGUSR1 - 1)))
    return False


def _signal(pid: int) -> None:
    try:
        os.kill(pid, signal.SIGUSR1)
    except ProcessLookupError:
        return
    except PermissionError as error:
        message = f"cannot send SIGUSR1 to process {pid}: {error.strerror}"
        raise PermissionError(error.errno, message) from error


def _run(argv: list[str], *, quiet: bool = False) -> Optional[str]:
    try:
        completed = subprocess.run(
            argv,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            errors="replace",
            check=False,
            timeout=COMMAND_TIMEOUT,
        )
    except FileNotFoundError:
        return None
    except (OSError, subprocess.TimeoutExpired) as error:
        _warn(f"{argv[0]}: {error}")
        return None
    if completed.returncode == 0:
        return completed.stdout
    if not quiet:
        detail = completed.stderr.strip() or f"exit status {completed.returncode}"
        _warn(f"{' '.join(argv)}: {detail}")
    return None


def _apply_wallpaper(theme: str, home: Path) -> None:
    for extension in ("jpg", "png", "jpeg", "webp"):
        path = home / "flavors" / "backgrounds" / f"{theme}.{extension}"
        if not path.is_file():
            continue
        if which("wallpaper"):
            _run(["wallpaper", "set", str(path)])
        elif which("waypaper"):
            _run(["waypaper", "--wallpaper", str(path)])
        return


def _reload_neovim() -> None:
    runtime = Path(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}"))
    temporary = Path("/tmp") / f"nvim.{os.environ.get('USER', '')}"
    sockets = set(runtime.glob("nvim.*.0")) | set(temporary.rglob("nvim.*.0"))
    for path in sorted(sockets):
        if path.is_socket():
            _run(["nvim", "--server", str(path), "--remote-send", "<Cmd>OsyxFlip<CR>"])


def _apply_thyx(theme: str) -> None:
    directory = Path(os.environ.get("_OSYX_THYX_DIR", THYX))
    metadata = directory / "metadata.desktop"
    if not metadata.is_file():
        return
    preset = theme if (directory / "presets" / f"{theme}.conf").is_file() else "cinder"
    try:
        lines = metadata.read_text(encoding="utf-8").splitlines(keepends=True)
        mode = stat.S_IMODE(metadata.stat().st_mode)
        content = "".join(
            f"ConfigFile=presets/{preset}.conf\n"
            if line.startswith("ConfigFile=")
            else line
            for line in lines
        )
        with NamedTemporaryFile(
            mode="w", encoding="utf-8", dir=directory, delete_on_close=False
        ) as staged:
            staged.write(content)
            staged.flush()
            # sddm reads the theme as its own user.
            os.chmod(staged.name, mode)
            os.replace(staged.name, metadata)
    except OSError as error:
        _warn(f"Thyx: {error}")


def _sync_bootyx(home: Path) -> None:
    if which("bootyx") is None:
        return
    log = home / ".cache/osyx/bootyx/sync.log"
    try:
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open("ab") as output:
            # a sync rebuilds the initramfs and outlives the theme switch.
            subprocess.Popen(
                ["bootyx", "sync"],
                stdin=subprocess.DEVNULL,
                stdout=output,
                stderr=output,
                start_new_session=True,
            )
    except OSError as error:
        _warn(f"Bootyx: {error}")


def _warn(message: str) -> None:
    print(f"Flavors: {message}", file=sys.stderr)
