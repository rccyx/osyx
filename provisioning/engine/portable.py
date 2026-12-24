import tempfile
from dataclasses import dataclass
from pathlib import Path

from provisioning.engine.command import root
from provisioning.engine.receipt import read, save
from provisioning.engine.release import Release, fetch

__all__ = ["App", "install", "uninstall"]


@dataclass(frozen=True, slots=True)
class App:
    """An app from its maker's archive, unpacked to /opt."""

    name: str
    release: Release
    # the script that becomes the command
    launcher: Path

    @property
    def folder(self) -> Path:
        return Path("/opt") / self.name

    @property
    def command(self) -> Path:
        return Path("/usr/local/bin") / self.name


def install(app: App) -> bool:
    known = read(app.name).get("release", [])[-1:] == [app.release.sha256]
    if known and app.command.is_file():
        return False
    with tempfile.TemporaryDirectory() as scratch:
        [unpacked] = fetch(app.release, Path(scratch)).iterdir()
        root("rm", "-rf", "--", str(app.folder))
        root("cp", "-rT", "--", str(unpacked), str(app.folder))
    root("install", "-Dm755", str(app.launcher), str(app.command))
    save(app.name, {"release": [app.release.sha256]})
    return True


def uninstall(app: App) -> None:
    root("rm", "-rf", "--", str(app.folder), str(app.command))
