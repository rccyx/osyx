import filecmp
import shutil
import subprocess
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
BUILT = APP / "build/release/notifications"
BINARY = Path.home() / ".local/bin/notifications"
SETTINGS = Path.home() / ".config/osyx/notifications"
HERALD = Path.home() / ".config/systemd/user/herald.service"


def _install_binary() -> bool:
    if (
        BINARY.is_file()
        and not BINARY.is_symlink()
        and filecmp.cmp(BUILT, BINARY, shallow=False)
    ):
        return False
    BINARY.parent.mkdir(parents=True, exist_ok=True)
    BINARY.unlink(missing_ok=True)
    shutil.copy(BUILT, BINARY)
    return True


def _install_settings() -> bool:
    SETTINGS.mkdir(parents=True, exist_ok=True)
    changed = False
    for source in (APP / "config").iterdir():
        target = SETTINGS / source.name
        if not target.exists() and not target.is_symlink():
            shutil.copy(source, target)
            changed = True
    return changed


def _show_new_window() -> None:
    if HERALD.is_file() and Path("/run/systemd/system").is_dir():
        subprocess.run(["systemctl", "--user", "restart", HERALD.name], check=True)


def main() -> None:
    fresh = _install_binary()
    changed = _install_settings() or fresh
    if fresh:
        _show_new_window()
    print("notifications installed" if changed else "notifications already installed")


if __name__ == "__main__":
    main()
