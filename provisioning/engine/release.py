import hashlib
import os
import platform
import shutil
import subprocess
import tarfile
import time
import zipfile
from dataclasses import dataclass
from pathlib import Path

from provisioning.engine.command import run

__all__ = ["ARCHITECTURE", "Release", "download", "either", "fetch"]

# in Debian's words
ARCHITECTURE = {"x86_64": "amd64", "aarch64": "arm64"}[platform.machine()]

PATIENCE = 30
PAUSE = 2
# the server refused to continue the file
REFUSED = (22, 33)
CURL = (
    *("curl", "--fail", "--silent", "--show-error", "--location"),
    *("--connect-timeout", str(PATIENCE)),
    *("--speed-limit", "1", "--speed-time", str(PATIENCE)),
    *("--continue-at", "-"),
)


@dataclass(frozen=True, slots=True)
class Release:
    url: str
    sha256: str


def either(*, amd64: Release, arm64: Release) -> Release:
    """The one for this computer."""
    return arm64 if ARCHITECTURE == "arm64" else amd64


def download(release: Release, scratch: Path) -> Path:
    """Download a release into scratch and verify it."""
    cache = Path(os.environ.get("XDG_CACHE_HOME", str(Path.home() / ".cache")))
    partial = cache / "osyx/downloads" / release.sha256
    partial.parent.mkdir(parents=True, exist_ok=True)
    if _digest(partial) != release.sha256:
        _resume(release.url, partial)
        digest = _digest(partial)
        if digest != release.sha256:
            partial.unlink()
            raise ValueError(f"checksum mismatch for {release.url}: {digest}")
    return Path(shutil.move(partial, scratch / "archive"))


def fetch(release: Release, scratch: Path) -> Path:
    """Download a release archive, verify it and unpack it inside scratch."""
    archive = download(release, scratch)
    unpacked = scratch / "unpacked"
    unpacked.mkdir()
    if release.url.endswith(".zip"):
        with zipfile.ZipFile(archive) as bundle:
            bundle.extractall(unpacked)
    else:
        with tarfile.open(archive) as bundle:
            bundle.extractall(unpacked, filter="data")
    return unpacked


def _resume(url: str, partial: Path) -> None:
    """Continue the file after every cut, until nothing arrives anymore."""
    arrived = time.monotonic()
    while True:
        before = _size(partial)
        try:
            run(*CURL, "--output", str(partial), url)
        except subprocess.CalledProcessError as error:
            if _size(partial) > before:
                arrived = time.monotonic()
            elif time.monotonic() - arrived >= PATIENCE:
                raise
            if error.returncode in REFUSED:
                partial.unlink(missing_ok=True)
            time.sleep(PAUSE)
        else:
            return


def _size(path: Path) -> int:
    return path.stat().st_size if path.is_file() else 0


def _digest(path: Path) -> str:
    if not path.is_file():
        return ""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()
