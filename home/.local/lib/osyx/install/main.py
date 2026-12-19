import argparse
import os
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile
from enum import IntEnum
from functools import partial
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Optional

from . import SUFFIXES, InstallError, run, suffix_of
from .archive import extract
from .publish import App, Install, publish

ARCH_TAIL = re.compile(
    r"(?:[-_ ]+(?:amd64|x86_64|arm64|aarch64|i[3-6]86|linux|gnu|musl|universal|portable))+$",
    re.IGNORECASE,
)
VERSION_TAIL = re.compile(r"[-_ ]+v?[0-9]+(?:[._-][0-9A-Za-z]+)*$")
IGNORED_DIRS = {".git", "__MACOSX", "node_modules", "doc", "man", "debug"}


class Options(argparse.Namespace):
    path: Optional[Path]


class Exit(IntEnum):
    OK = 0
    FAILED = 1


def main() -> Exit:
    parser = argparse.ArgumentParser(
        prog="install",
        description="Install a local Debian package, AppImage, or application archive.",
        epilog=f"Supported formats: {', '.join(SUFFIXES)}",
    )
    parser.add_argument(
        "path", type=Path, nargs="?", help="pick from this directory if omitted"
    )
    args = parser.parse_args(namespace=Options())

    try:
        source = args.path or _pick(_local_packages(), "package")
        if source is not None:
            _install(source.resolve(strict=True))
    except (
        InstallError,
        EOFError,
        OSError,
        tarfile.TarError,
        zipfile.BadZipFile,
        ValueError,
    ) as error:
        print(f"install: {error}", file=sys.stderr)
        return Exit.FAILED
    return Exit.OK


def _install(source: Path) -> None:
    suffix = suffix_of(source)
    if not source.is_file() or not suffix:
        raise InstallError(f"unsupported package: {source}")
    if suffix == ".deb":
        run(["sudo", "apt", "install", str(source)])
        return

    opt = Path.home() / ".local/opt"
    opt.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix=".install-", dir=opt) as temporary:
        stage = Path(temporary) / "payload"
        stage.mkdir()
        if suffix == ".appimage":
            _stage_appimage(source, stage)
        else:
            _stage_archive(source, stage)


def _stage_appimage(source: Path, stage: Path) -> None:
    app = _app(source)
    executable = stage / f"{app.slug}.AppImage"
    shutil.copyfile(source, executable)
    executable.chmod(0o755)
    publish(Install(app=app, root=stage, executable=executable))


def _stage_archive(source: Path, stage: Path) -> None:
    extract(source, stage)
    entries = list(stage.iterdir())
    root = (
        entries[0]
        if len(entries) == 1 and entries[0].is_dir() and not entries[0].is_symlink()
        else stage
    )
    files = [path for path in sorted(root.rglob("*")) if _usable(path, root)]

    for suffix in (".appimage", ".deb"):
        embedded = [path for path in files if suffix_of(path) == suffix]
        if embedded:
            if selected := _pick(embedded, "embedded package"):
                _install(selected)
            return

    app = _app(source)
    candidates = [path for path in files if _launchable(path)]
    rank = partial(_rank, app)
    ranked = sorted(candidates, key=rank)
    if not ranked:
        raise InstallError(f"no launchable executable in {source.name}")
    best = rank(ranked[0])
    if executable := _pick(
        [path for path in ranked if rank(path) == best], "executable"
    ):
        publish(Install(app=app, root=root, executable=executable))


def _pick(paths: list[Path], label: str) -> Optional[Path]:
    if not paths:
        raise InstallError(f"no supported {label}s found")
    if len(paths) == 1:
        return paths[0]
    try:
        selected = subprocess.run(
            ["fzf", "--read0", "--print0", "--no-multi", f"--prompt=select {label}> "],
            input=b"".join(os.fsencode(path) + b"\0" for path in paths),
            stdout=subprocess.PIPE,
            check=False,
        )
    except FileNotFoundError as error:
        raise InstallError(
            f"multiple {label}s found, selection requires fzf"
        ) from error
    if selected.returncode in (1, 130):
        return None
    if selected.returncode:
        raise InstallError(f"fzf exited with status {selected.returncode}")
    record, separator, extra = selected.stdout.partition(b"\0")
    path = Path(os.fsdecode(record))
    if not separator or extra or path not in paths:
        raise InstallError(f"fzf did not select exactly one {label}")
    return path


def _local_packages() -> list[Path]:
    return sorted(
        path for path in Path.cwd().iterdir() if path.is_file() and suffix_of(path)
    )


def _app(source: Path) -> App:
    stem = source.name[: -len(suffix_of(source))]
    cleaned = ARCH_TAIL.sub("", VERSION_TAIL.sub("", ARCH_TAIL.sub("", stem)))
    name = " ".join(re.split(r"[-_\s]+", cleaned or stem)).strip() or "App"
    slug = _slug(name) or "app"
    return App(name=name, slug=slug)


def _slug(name: str) -> str:
    return re.sub(r"[^a-z0-9.+]+", "-", name.lower()).strip("-.")


def _usable(path: Path, root: Path) -> bool:
    parents = path.relative_to(root).parts[:-1]
    return path.is_file() and not path.is_symlink() and IGNORED_DIRS.isdisjoint(parents)


def _launchable(path: Path) -> bool:
    name = path.name.lower()
    return (
        name not in {"appimaged", "chrome-sandbox"}
        and not name.endswith((".so", ".dll", ".dylib", ".desktop"))
        and ".so." not in name
        and os.access(path, os.X_OK)
    )


def _rank(app: App, path: Path) -> int:
    name = _slug(path.name)
    if name == app.slug:
        return 0
    if name.startswith(app.slug + "-"):
        return 1
    return 2 if path.parent.name == "bin" else 3


if __name__ == "__main__":
    sys.exit(main())
