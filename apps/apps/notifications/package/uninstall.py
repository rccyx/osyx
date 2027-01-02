import os
import subprocess
from pathlib import Path

BINARY = Path.home() / ".local/bin/notifications"
HERALD = Path.home() / ".config/systemd/user/herald.service"


def _stop() -> None:
    if HERALD.is_file() and Path("/run/systemd/system").is_dir():
        subprocess.run(["systemctl", "--user", "stop", HERALD.name], check=True)


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/notifications.log").unlink(missing_ok=True)


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink()
    if installed:
        _stop()
    BINARY.unlink(missing_ok=True)
    _remove_log()
    print("notifications uninstalled" if installed else "notifications not installed")


if __name__ == "__main__":
    main()
