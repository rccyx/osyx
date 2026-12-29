import shutil
from pathlib import Path

ICONS = Path.home() / ".local/share/osyx/icons"


def main() -> None:
    if not ICONS.exists():
        print("icons not installed")
        return
    shutil.rmtree(ICONS)
    print("icons uninstalled")


if __name__ == "__main__":
    main()
