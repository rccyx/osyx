import os
from pathlib import Path

BINARY = Path.home() / ".local/bin/launcher"


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/launcher.log").unlink(missing_ok=True)


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink()
    BINARY.unlink(missing_ok=True)
    _remove_log()
    print("launcher uninstalled" if installed else "launcher not installed")


if __name__ == "__main__":
    main()
