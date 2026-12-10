import hashlib
import re
import shutil
import tarfile
import tempfile
from dataclasses import dataclass
from pathlib import Path

from builders.command import query, run
from builders.errors import BuildError

__all__ = ["Archive", "Repository", "archive_source", "digest", "git_source"]


@dataclass(frozen=True)
class Archive:
    url: str
    checksum: str
    algorithm: str


@dataclass(frozen=True)
class Repository:
    url: str
    ref: str


def digest(path: Path, algorithm: str = "sha256") -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, algorithm).hexdigest()


def archive_source(spec: Archive, destination: Path) -> None:
    marker = destination / ".source-checksum"
    if marker.is_file() and marker.read_text().strip() == spec.checksum:
        return
    destination.parent.mkdir(parents=True, exist_ok=True)
    archive = destination.parent / f"{destination.name}.archive"
    if not archive.is_file() or digest(archive, spec.algorithm) != spec.checksum:
        _download(spec, archive)
    _extract(archive, destination)
    marker.write_text(spec.checksum + "\n")


def git_source(spec: Repository, destination: Path) -> None:
    destination.parent.mkdir(parents=True, exist_ok=True)
    if not (destination / ".git").is_dir():
        run(
            [
                "git",
                "clone",
                "--no-checkout",
                "--filter=blob:none",
                spec.url,
                destination,
            ]
        )
    origin = query(["git", "-C", destination, "remote", "get-url", "origin"])
    if origin != spec.url:
        raise BuildError(f"source origin mismatch: {destination}")
    run(["git", "-C", destination, "fetch", "--depth=1", "origin", spec.ref])
    run(["git", "-C", destination, "checkout", "--detach", "--force", "FETCH_HEAD"])
    run(["git", "-C", destination, "clean", "-ffdqx"])
    run(["git", "-C", destination, "submodule", "sync", "--recursive"])
    run(
        [
            "git",
            "-C",
            destination,
            "submodule",
            "update",
            "--init",
            "--recursive",
            "--force",
        ]
    )
    head = query(["git", "-C", destination, "rev-parse", "HEAD"])
    if re.fullmatch("[a-fA-F0-9]{40}", spec.ref) and head != spec.ref.lower():
        raise BuildError(f"source revision mismatch: {destination}")
    if (
        query(
            ["git", "-C", destination, "status", "--porcelain", "--untracked-files=all"]
        )
        != ""
    ):
        raise BuildError(f"source is not clean: {destination}")


def _download(spec: Archive, destination: Path) -> None:
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        candidate = Path(temporary) / "archive"
        run(
            [
                "curl",
                "--disable",
                "--fail",
                "--location",
                "--proto",
                "=https",
                "--retry",
                "3",
                "--connect-timeout",
                "15",
                "--output",
                candidate,
                spec.url,
            ]
        )
        if digest(candidate, spec.algorithm) != spec.checksum:
            raise BuildError(f"source checksum mismatch: {spec.url}")
        candidate.replace(destination)


def _extract(archive: Path, destination: Path) -> None:
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        directory = Path(temporary)
        with tarfile.open(archive) as payload:
            payload.extractall(directory, filter="data")
        roots = list(directory.iterdir())
        if len(roots) != 1 or not roots[0].is_dir() or roots[0].is_symlink():
            raise BuildError(f"unexpected archive layout: {archive}")
        if destination.exists():
            shutil.rmtree(destination)
        roots[0].replace(destination)
