import hashlib
import tarfile
import zipfile
from dataclasses import dataclass
from pathlib import Path

from provisioning.command import run

__all__ = ["Release", "fetch"]


@dataclass(frozen=True, slots=True)
class Release:
    url: str
    sha256: str


def fetch(release: Release, scratch: Path) -> Path:
    """Download a release archive, verify it and unpack it inside scratch."""
    archive = scratch / "archive"
    run("curl", "-fsSL", release.url, "-o", str(archive))
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if digest != release.sha256:
        raise ValueError(f"checksum mismatch for {release.url}: {digest}")
    unpacked = scratch / "unpacked"
    unpacked.mkdir()
    if release.url.endswith(".zip"):
        with zipfile.ZipFile(archive) as bundle:
            bundle.extractall(unpacked)
    else:
        with tarfile.open(archive) as bundle:
            bundle.extractall(unpacked, filter="data")
    return unpacked
