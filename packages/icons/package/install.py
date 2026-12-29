import shutil
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1]
ICONS = Path.home() / ".local/share/osyx/icons"


def _icons(folder: Path) -> dict[str, bytes]:
    return {file.name: file.read_bytes() for file in folder.glob("*.svg")}


def main() -> None:
    if _icons(ICONS) == _icons(SOURCE):
        print("icons already installed")
        return
    if ICONS.exists():
        shutil.rmtree(ICONS)
    ICONS.mkdir(parents=True)
    for icon in SOURCE.glob("*.svg"):
        shutil.copy(icon, ICONS)
    print("icons installed")


if __name__ == "__main__":
    main()
