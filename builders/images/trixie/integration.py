import os
import shutil
import sys
import tempfile
from pathlib import Path

from builders.cache import workspace
from builders.command import Options, run
from builders.errors import BuildError
from builders.receipt import STATE, read_receipt

STAGES = Path.home() / ".local/share/builders-stage-cache"


def _provision(action: str, target: str) -> None:
    # if you run this on your machine it's ok, BUT
    # Docker has no login session to provide hyprland's runtime directory.
    with tempfile.TemporaryDirectory(prefix="osyx-runtime-") as runtime:
        options = Options(env={**os.environ, "XDG_RUNTIME_DIR": runtime})
        run([sys.executable, "-B", "-m", "builders", action, target, "--yes"], options)


def _restore(target: str) -> None:
    source = STAGES / target
    destination = workspace(target).stages
    if source.is_dir():
        shutil.copytree(source, destination, symlinks=True, dirs_exist_ok=True)


def _save(target: str) -> None:
    source = workspace(target).stages
    if not source.is_dir():
        return
    destination = STAGES / target
    if destination.exists():
        shutil.rmtree(destination)
    shutil.copytree(source, destination, symlinks=True)


def _files(target: str) -> set[Path]:
    paths: set[Path] = set()
    for file in (STATE / target).glob("*.json"):
        receipt = read_receipt(file)
        if receipt:
            paths.update(Path(name) for name in receipt.files)
    if not paths:
        raise BuildError(f"no managed files installed for {target}")
    return paths


def _build(target: str) -> None:
    _restore(target)
    _provision("plan", target)
    try:
        _provision("apply", target)
        _provision("doctor", target)
        _provision("apply", target)
        _provision("doctor", target)
    finally:
        _save(target)


def main() -> None:
    if not Path("/.dockerenv").is_file():
        raise BuildError("builder integration must run inside Docker")
    STAGES.mkdir(parents=True, exist_ok=True)
    for target in ("gcc", "hypr"):
        _build(target)
    for target in ("hypr", "gcc"):
        files = _files(target)
        _provision("destroy", target)
        if any(path.exists() or path.is_symlink() for path in files):
            raise BuildError(f"managed files remain after destroying {target}")
        if (STATE / target).exists():
            raise BuildError(f"receipts remain after destroying {target}")


if __name__ == "__main__":
    main()
