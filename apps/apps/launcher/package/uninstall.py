import shutil
from pathlib import Path

BINARY = Path.home() / ".local/bin/launcher"
ICONS = Path.home() / ".local/share/osyx/icons"


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink() or ICONS.exists()
    BINARY.unlink(missing_ok=True)
    if ICONS.exists():
        shutil.rmtree(ICONS)
    print("launcher uninstalled" if installed else "launcher not installed")


if __name__ == "__main__":
    main()
