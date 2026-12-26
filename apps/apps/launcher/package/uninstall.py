import shutil
from pathlib import Path

BINARY = Path.home() / ".local/bin/launcher"
SHARE = Path.home() / ".local/share/osyx/launcher"


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink() or SHARE.exists()
    BINARY.unlink(missing_ok=True)
    if SHARE.exists():
        shutil.rmtree(SHARE)
    print("launcher uninstalled" if installed else "launcher not installed")


if __name__ == "__main__":
    main()
