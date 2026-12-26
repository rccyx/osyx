import filecmp
import shutil
import subprocess
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
UNITS = Path.home() / ".config/systemd/user"
THEME = Path.home() / ".config/osyx/clock/theme.toml"
WORKER = ("clock-worker.path", "clock-worker.service")


def _install(source: Path, target: Path) -> bool:
    if (
        target.is_file()
        and not target.is_symlink()
        and filecmp.cmp(source, target, shallow=False)
    ):
        return False
    target.parent.mkdir(parents=True, exist_ok=True)
    target.unlink(missing_ok=True)
    shutil.copy(source, target)
    return True


def _install_theme() -> bool:
    if THEME.exists() or THEME.is_symlink():
        return False
    return _install(APP / "config/theme.toml", THEME)


def _start_worker(changed: bool) -> None:
    systemctl = ("systemctl", "--user")
    subprocess.run([*systemctl, "enable", "--quiet", *WORKER], check=True)
    if Path("/run/systemd/system").is_dir():
        start = "restart" if changed else "start"
        subprocess.run([*systemctl, start, *WORKER], check=True)


def main() -> None:
    binary = Path.home() / ".local/bin/clock"
    changed = [_install(APP / "build/release/clock", binary)]
    changed += [_install(APP / "systemd" / unit, UNITS / unit) for unit in WORKER]
    _start_worker(any(changed))
    changed.append(_install_theme())
    print("clock installed" if any(changed) else "clock already installed")


if __name__ == "__main__":
    main()
