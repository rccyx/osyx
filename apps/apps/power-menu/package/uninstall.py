import os
import subprocess
from pathlib import Path

BINARY = Path.home() / ".local/bin/power-menu"


def _cancel_plan() -> None:
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    if runtime and (Path(runtime) / "power-menu/plan.json").is_file():
        subprocess.run([BINARY, "cancel"], check=True)


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/power-menu.log").unlink(missing_ok=True)


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink()
    if installed:
        _cancel_plan()
    BINARY.unlink(missing_ok=True)
    _remove_log()
    print("power-menu uninstalled" if installed else "power-menu not installed")


if __name__ == "__main__":
    main()
