import shutil
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1]
ICONS = Path.home() / ".local/share/osyx/icons"
YOURS = Path.home() / ".config/osyx/icons/icons.toml"


def _shipped(folder: Path) -> dict[str, bytes]:
    files = [*folder.glob("svg/*.svg"), *folder.glob("icons.toml")]
    return {str(file.relative_to(folder)): file.read_bytes() for file in files}


def _install_icons() -> bool:
    shipped = _shipped(SOURCE)
    if _shipped(ICONS) == shipped:
        return False
    (ICONS / "svg").mkdir(parents=True, exist_ok=True)
    for name in _shipped(ICONS).keys() - shipped.keys():
        (ICONS / name).unlink()
    for name, content in shipped.items():
        (ICONS / name).write_bytes(content)
    return True


def _install_yours() -> bool:
    if YOURS.exists() or YOURS.is_symlink():
        return False
    (YOURS.parent / "svg").mkdir(parents=True, exist_ok=True)
    shutil.copy(SOURCE / "yours.toml", YOURS)
    return True


def main() -> None:
    changed = [_install_icons(), _install_yours()]
    print("icons installed" if any(changed) else "icons already installed")


if __name__ == "__main__":
    main()
