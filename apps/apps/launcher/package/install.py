import filecmp
import shutil
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
BUILT = APP / "build/release/launcher"
BINARY = Path.home() / ".local/bin/launcher"
PACKAGE = APP.parents[2] / "packages/icons"
ICONS = Path.home() / ".local/share/osyx/icons"
SETTINGS = Path.home() / ".config/osyx/launcher"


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


def _icons(folder: Path) -> dict[str, bytes]:
    return {file.name: file.read_bytes() for file in folder.glob("*.svg")}


def _install_icons() -> bool:
    if _icons(ICONS) == _icons(PACKAGE):
        return False
    if ICONS.exists():
        shutil.rmtree(ICONS)
    ICONS.mkdir(parents=True)
    for icon in PACKAGE.glob("*.svg"):
        shutil.copy(icon, ICONS)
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
    changed = [_install_binary(), _install_icons(), _install_settings()]
    print("launcher installed" if any(changed) else "launcher already installed")


if __name__ == "__main__":
    main()
