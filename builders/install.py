import argparse
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from fcntl import LOCK_EX, flock
from pathlib import Path
from typing import Optional, cast

from tui import console

from builders import Exit
from builders.command import Options, run
from builders.errors import BuildError
from builders.receipt import (
    STATE,
    Receipt,
    fingerprint_path,
    read_receipt,
    receipt_path,
    write_receipt,
)

__all__ = ["Stage", "destroy", "install", "installed", "remove", "verify"]

ROOT = Path(__file__).resolve().parent.parent
PREFIX = Path("/usr/local")
GCC_PREFIX = PREFIX / "lib/gccyx"
PRIVATE_PREFIX = PREFIX / "lib/hypr-builder"
SESSION = Path("/usr/share/wayland-sessions/hyprland.desktop")
GCC_FILES = frozenset(
    {
        PREFIX / "bin/gcc",
        PREFIX / "bin/g++",
        Path("/etc/ld.so.conf.d/gccyx.conf"),
    }
)


@dataclass(frozen=True)
class Stage:
    target: str
    name: str
    path: Path
    key: str

    @property
    def receipt(self) -> Path:
        return receipt_path(self.target, self.name)


def installed(stage: Stage) -> bool:
    receipt = read_receipt(stage.receipt)
    if receipt is None or receipt.key != stage.key or receipt.pending:
        return False
    return all(
        fingerprint_path(Path(name)) == checksum
        for name, checksum in receipt.files.items()
    )


def verify(target: str, name: str) -> None:
    receipt = read_receipt(receipt_path(target, name))
    if receipt is None:
        raise BuildError(f"missing installation receipt: {target}/{name}")
    if not receipt.files:
        raise BuildError(f"empty installation receipt: {target}/{name}")
    receipt.verify()


def install(stage: Stage) -> None:
    _elevate(["apply", stage.target, stage.name, str(stage.path.resolve()), stage.key])


def remove(target: str, name: str) -> None:
    _elevate(["remove", target, name])


def destroy(target: str) -> None:
    _elevate(["destroy", target])


def _elevate(argv: list[str]) -> None:
    run(
        ["/usr/bin/python3", "-B", "-m", "builders.install", *argv],
        Options(cwd=ROOT, root=True),
    )


def _allowed(target: str, path: Path) -> bool:
    if target == "gcc":
        return path in GCC_FILES or path.is_relative_to(GCC_PREFIX)
    return path == SESSION or (
        path.is_relative_to(PREFIX)
        and not path.is_relative_to(GCC_PREFIX)
        and path not in GCC_FILES
    )


def _assert_destination(target: str, path: Path) -> None:
    if not path.is_absolute() or ".." in path.parts or not _allowed(target, path):
        raise BuildError(f"unmanaged destination: {path}")
    for parent in path.parents:
        if parent.is_symlink() or (parent.exists() and not parent.is_dir()):
            raise BuildError(f"invalid installation parent: {parent}")


def _inventory(stage: Stage) -> dict[str, str]:
    files: dict[str, str] = {}
    for source in sorted(stage.path.rglob("*")):
        if source.is_dir() and not source.is_symlink():
            continue
        destination = Path("/") / source.relative_to(stage.path)
        _assert_destination(stage.target, destination)
        checksum = fingerprint_path(source)
        if checksum is None or checksum == "unsupported":
            raise BuildError(f"unsupported staged artifact: {source}")
        if source.is_file() and not source.is_symlink():
            if stat.S_IMODE(source.stat().st_mode) & 0o7000:
                raise BuildError(f"privileged staged artifact: {source}")
        files[str(destination)] = checksum
    if not files:
        raise BuildError(f"empty build stage: {stage.path}")
    return files


def _check_owned(target: str, accepted: dict[str, list[str]]) -> None:
    for name, checksums in accepted.items():
        path = Path(name)
        _assert_destination(target, path)
        actual = fingerprint_path(path)
        if actual is not None and actual not in checksums:
            raise BuildError(f"unmanaged or modified installation file: {name}")


def _remove_owned(target: str, receipt: Receipt) -> None:
    accepted = receipt.pending or {
        name: [checksum] for name, checksum in receipt.files.items()
    }
    _check_owned(target, accepted)
    for name in sorted(accepted, reverse=True):
        Path(name).unlink(missing_ok=True)
    _remove_dirs(receipt.directories)


def _remove_dirs(directories: tuple[str, ...]) -> None:
    for name in sorted(set(directories), key=len, reverse=True):
        directory = Path(name)
        if directory.is_symlink() or not directory.is_dir():
            continue
        if not any(directory.iterdir()):
            directory.rmdir()


def _created_dirs(
    files: dict[str, str], previous: Optional[Receipt]
) -> tuple[str, ...]:
    directories = set(previous.directories if previous else ())
    for name in files:
        for parent in Path(name).parents:
            if not parent.exists():
                directories.add(str(parent))
    return tuple(sorted(directories, key=_directory_order))


def _directory_order(name: str) -> tuple[int, str]:
    return len(name), name


def _copy(source: Path, destination: Path) -> None:
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        candidate = Path(temporary) / destination.name
        if source.is_symlink():
            candidate.symlink_to(os.readlink(source))
        else:
            shutil.copyfile(source, candidate)
            candidate.chmod(stat.S_IMODE(source.stat().st_mode))
        candidate.replace(destination)


def _recover(stage: Stage) -> Optional[Receipt]:
    previous = read_receipt(stage.receipt)
    if previous is not None and previous.pending:
        _remove_owned(stage.target, previous)
        stage.receipt.unlink()
        return None
    return previous


def _apply(stage: Stage) -> None:
    previous = _recover(stage)
    files = _inventory(stage)
    old = previous.files if previous else {}
    accepted = {name: [checksum] for name, checksum in old.items()}
    # absent files are safe to restore, existing unowned files are conflicts
    _check_owned(stage.target, accepted)
    for name, checksum in files.items():
        if name not in old and fingerprint_path(Path(name)) is not None:
            raise BuildError(f"installation collision: {name}")
        accepted.setdefault(name, []).append(checksum)
    directories = _created_dirs(files, previous)
    write_receipt(stage.receipt, Receipt(stage.key, files, directories, accepted))
    for name, checksum in files.items():
        destination = Path(name)
        _copy(stage.path / destination.relative_to("/"), destination)
        if fingerprint_path(destination) != checksum:
            raise BuildError(f"installed artifact mismatch: {name}")
    for name in old.keys() - files.keys():
        Path(name).unlink(missing_ok=True)
    _remove_dirs(directories)
    run(["ldconfig"])
    write_receipt(stage.receipt, Receipt(stage.key, files, directories, {}))


def _remove(target: str, path: Path) -> tuple[str, ...]:
    receipt = read_receipt(path)
    if receipt is None:
        return ()
    _remove_owned(target, receipt)
    path.unlink()
    return receipt.directories


def _destroy(target: str) -> None:
    directory = STATE / target
    if target == "gcc" and any((STATE / "hypr").glob("*.json")):
        raise BuildError("destroy the Hyprland stack before GCC")
    receipts = sorted(directory.glob("*.json"), reverse=True)
    for path in receipts:
        receipt = read_receipt(path)
        if receipt is not None:
            _check_owned(
                target,
                receipt.pending
                or {name: [checksum] for name, checksum in receipt.files.items()},
            )
    directories: list[str] = []
    for path in receipts:
        directories.extend(_remove(target, path))
    _remove_dirs(tuple(directories))
    if directory.is_dir() and not any(directory.iterdir()):
        directory.rmdir()
    run(["ldconfig"])


class Arguments(argparse.Namespace):
    action: str
    target: str
    name: Optional[str]
    stage: Optional[Path]
    key: Optional[str]


def _main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("apply", "remove", "destroy"))
    parser.add_argument("target", choices=("gcc", "hypr"))
    parser.add_argument("name", nargs="?")
    parser.add_argument("stage", nargs="?", type=Path)
    parser.add_argument("key", nargs="?")
    args = cast(Arguments, parser.parse_args())
    if os.geteuid() != 0:
        raise BuildError("installation operation requires root")
    target = str(args.target)
    STATE.mkdir(mode=0o755, exist_ok=True)
    with (STATE / ".lock").open("a") as lock:
        flock(lock, LOCK_EX)
        if args.action == "destroy":
            _destroy(target)
        elif args.action == "remove":
            if args.name is None:
                parser.error("remove requires a component")
            _remove(target, receipt_path(target, args.name))
            run(["ldconfig"])
        else:
            if args.name is None or args.stage is None or args.key is None:
                parser.error("apply requires component, stage and key")
            _apply(Stage(target, args.name, args.stage, args.key))


if __name__ == "__main__":
    try:
        _main()
    except (BuildError, OSError, subprocess.SubprocessError) as exc:
        console.error(f"builders install: {exc}")
        sys.exit(Exit.FAILED)
