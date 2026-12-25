import tempfile
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from provisioning.engine import apt
from provisioning.engine.command import root
from provisioning.engine.receipt import read, record, save
from provisioning.engine.release import Release, download

__all__ = ["App", "install", "uninstall"]


@dataclass(frozen=True, slots=True)
class App:
    """An app from its maker's own .deb files, each pinned by checksum."""

    block: str
    packages: tuple[str, ...]
    releases: tuple[Release, ...]


def install(app: App) -> bool:
    pins = [release.sha256 for release in app.releases]
    known = read(app.block).get("release", [])
    if pins == known and apt.installed(app.packages) == set(app.packages):
        return False
    before = apt.sources()
    with tempfile.TemporaryDirectory() as scratch:
        # apt reads the files as its own _apt user.
        Path(scratch).chmod(0o755)
        files = _download(app.releases, Path(scratch))
        # apt only fetches the libraries these need, the app is in the files.
        apt.get("install", "--no-install-recommends", "--allow-downgrades", *files)
    save(app.block, {"sources": apt.unowned(apt.sources() - before)})
    record(app.block, {"release": pins})
    return True


def uninstall(app: App) -> None:
    sources = read(app.block).get("sources", [])
    apt.purge(*app.packages)
    if sources:
        root("rm", "-f", "--", *sources)


def _download(releases: Sequence[Release], scratch: Path) -> list[str]:
    files: list[str] = []
    for number, release in enumerate(releases):
        file = download(release, scratch).rename(scratch / f"{number}.deb")
        files.append(str(file))
    return files
