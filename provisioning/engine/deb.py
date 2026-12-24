import tempfile
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from provisioning.engine import apt
from provisioning.engine.command import root
from provisioning.engine.receipt import read, save
from provisioning.engine.release import Release, download

__all__ = ["App", "install", "uninstall"]

APT = ("env", "DEBIAN_FRONTEND=noninteractive", "apt-get", "-y")


@dataclass(frozen=True, slots=True)
class App:
    """An app from its maker's own .deb files, each pinned by checksum."""

    block: str
    packages: tuple[str, ...]
    releases: tuple[Release, ...]


def install(app: App) -> bool:
    pins = [release.sha256 for release in app.releases]
    known = read(app.block).get("release", [])
    if set(pins) <= set(known) and apt.installed(app.packages) == set(app.packages):
        return False
    before = apt.sources()
    with tempfile.TemporaryDirectory() as scratch:
        # apt reads the files as its own _apt user.
        Path(scratch).chmod(0o755)
        files = _download(app.releases, Path(scratch))
        # apt only fetches the libraries these need, the app is in the files.
        root(*APT, "install", "--no-install-recommends", *files)
    save(
        app.block,
        {"release": pins, "sources": apt.unowned(apt.sources() - before)},
    )
    return True


def uninstall(app: App) -> None:
    sources = read(app.block).get("sources", [])
    root(*APT, "purge", *app.packages)
    root(*APT, "autoremove", "--purge")
    if sources:
        root("rm", "-f", "--", *sources)


def _download(releases: Sequence[Release], scratch: Path) -> list[str]:
    files: list[str] = []
    for number, release in enumerate(releases):
        file = download(release, scratch).rename(scratch / f"{number}.deb")
        files.append(str(file))
    return files
