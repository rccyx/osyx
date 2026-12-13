"""Runs one stage of the builder integration test inside the Trixie image.

CI runs every stage as its own step, so a red step names the stage that broke:

    python3 -m builders.images.trixie.integration install gcc
    python3 -m builders.images.trixie.integration verify gcc
    python3 -m builders.images.trixie.integration rerun gcc
    python3 -m builders.images.trixie.integration save gcc
    python3 -m builders.images.trixie.integration uninstall gcc
"""

import os
import shutil
import sys
import tempfile
from pathlib import Path

from builders.cache import workspace
from builders.command import Options, run
from builders.errors import BuildError
from builders.receipt import STATE, read_receipt

__all__ = ["main"]

STAGES = Path.home() / ".local/share/builders-stage-cache"

COMMANDS = ("install", "verify", "rerun", "save", "uninstall")

TARGETS = ("gcc", "hypr")

USAGE = f"usage: integration {{{'|'.join(COMMANDS)}}} {{{'|'.join(TARGETS)}}}"


def main() -> None:
    if not Path("/.dockerenv").is_file():
        raise BuildError("builder integration must run inside Docker")
    args = sys.argv[1:]
    if len(args) != 2 or args[1] not in TARGETS:
        raise BuildError(USAGE)
    STAGES.mkdir(parents=True, exist_ok=True)
    _dispatch(args[0], args[1])


def _dispatch(command: str, target: str) -> None:
    match command:
        case "install":
            # completed stages from an earlier run install without recompiling
            _restore(target)
            _provision("plan", target)
            _provision("apply", target)
        case "verify":
            _provision("doctor", target)
        case "rerun":
            # a second apply has to reuse every stage and still pass doctor
            _provision("apply", target)
            _provision("doctor", target)
        case "save":
            _save(target)
        case "uninstall":
            _uninstall(target)
        case _:
            raise BuildError(USAGE)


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


def _uninstall(target: str) -> None:
    files = _files(target)
    _provision("destroy", target)
    if any(path.exists() or path.is_symlink() for path in files):
        raise BuildError(f"managed files remain after destroying {target}")
    if (STATE / target).exists():
        raise BuildError(f"receipts remain after destroying {target}")


def _files(target: str) -> set[Path]:
    paths: set[Path] = set()
    for file in (STATE / target).glob("*.json"):
        receipt = read_receipt(file)
        if receipt:
            paths.update(Path(name) for name in receipt.files)
    if not paths:
        raise BuildError(f"no managed files installed for {target}")
    return paths


if __name__ == "__main__":
    main()
