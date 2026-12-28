import os
import shutil
import subprocess
from pathlib import Path

HOME = Path.home()
BINARY = HOME / ".local/bin/clock"
UNITS = (
    HOME / ".config/systemd/user/clock-worker.path",
    HOME / ".config/systemd/user/clock-worker.service",
)
FOLDERS = (HOME / ".local/state/osyx/clock", HOME / ".local/share/osyx/clock")


def _remove_worker() -> None:
    units = [unit for unit in UNITS if unit.exists()]
    if not units:
        return
    systemctl = ("systemctl", "--user")
    names = [unit.name for unit in units]
    subprocess.run([*systemctl, "disable", "--quiet", "--now", *names], check=True)
    for unit in units:
        unit.unlink()
    subprocess.run([*systemctl, "daemon-reload"], check=True)


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/clock.log").unlink(missing_ok=True)


def main() -> None:
    installed = any(path.exists() for path in (BINARY, *UNITS, *FOLDERS))
    _remove_worker()
    BINARY.unlink(missing_ok=True)
    _remove_log()
    for folder in FOLDERS:
        if folder.exists():
            shutil.rmtree(folder)
    print("clock uninstalled" if installed else "clock not installed")


if __name__ == "__main__":
    main()
