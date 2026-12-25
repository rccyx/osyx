from pathlib import Path

BINARY = Path.home() / ".local/bin/plate"


def main() -> None:
    installed = BINARY.exists()
    BINARY.unlink(missing_ok=True)
    print("plate uninstalled" if installed else "plate not installed")


if __name__ == "__main__":
    main()
