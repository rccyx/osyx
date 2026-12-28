import os
from pathlib import Path

BINARY = Path.home() / ".local/bin/plate"


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/plate.log").unlink(missing_ok=True)


def main() -> None:
    installed = BINARY.exists()
    BINARY.unlink(missing_ok=True)
    _remove_log()
    print("plate uninstalled" if installed else "plate not installed")


if __name__ == "__main__":
    main()
