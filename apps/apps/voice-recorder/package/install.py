import filecmp
import shutil
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
BUILT = APP / "build/release/voice-recorder"
BINARY = Path.home() / ".local/bin/voice-recorder"
SETTINGS = Path.home() / ".config/osyx/voice-recorder"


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


def main() -> None:
    changed = [_install_binary(), _install_settings()]
    print(
        "voice-recorder installed"
        if any(changed)
        else "voice-recorder already installed"
    )


if __name__ == "__main__":
    main()
