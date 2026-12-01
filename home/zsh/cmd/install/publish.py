import os
import re
from contextlib import ExitStack
from dataclasses import dataclass
from fcntl import LOCK_EX, flock
from pathlib import Path

from . import InstallError


@dataclass(frozen=True, slots=True, kw_only=True)
class App:
    name: str
    slug: str


@dataclass(frozen=True, slots=True, kw_only=True)
class Install:
    app: App
    root: Path
    executable: Path


@dataclass(frozen=True, slots=True, kw_only=True)
class Publish:
    target: Path
    launcher: Path
    desktop: Path
    executable: Path
    entry: str


def publish(install: Install) -> None:
    home = Path.home()
    opt = home / ".local/opt"
    target = opt / install.app.slug
    launcher = home / ".local/bin" / install.app.slug
    data = Path(os.environ.get("XDG_DATA_HOME") or home / ".local/share")
    desktop = data / "applications" / f"{install.app.slug}.desktop"
    entry = _desktop(install.app.name, launcher)
    executable = target / install.executable.relative_to(install.root)
    for path in (launcher, desktop):
        path.parent.mkdir(parents=True, exist_ok=True)

    with ExitStack() as lock:
        directory = os.open(opt, os.O_RDONLY | os.O_DIRECTORY)
        lock.callback(os.close, directory)
        flock(directory, LOCK_EX)
        _commit(
            Publish(
                target=target,
                launcher=launcher,
                desktop=desktop,
                executable=executable,
                entry=entry,
            ),
            install.root,
        )
    print(f"Installed {install.app.name}\n  {launcher}\n  {desktop}")


def _commit(publish: Publish, stage: Path) -> None:
    for path in (publish.target, publish.launcher, publish.desktop):
        if path.exists(follow_symlinks=False):
            raise InstallError(f"already exists: {path}")
    with ExitStack() as rollback:
        stage.rename(publish.target)
        rollback.callback(publish.target.rename, stage)
        publish.launcher.symlink_to(publish.executable)
        rollback.callback(publish.launcher.unlink)
        with publish.desktop.open("x", encoding="utf-8") as desktop:
            rollback.callback(publish.desktop.unlink)
            desktop.write(publish.entry)
        rollback.pop_all()


def _desktop(name: str, launcher: Path) -> str:
    path = str(launcher)
    if "=" in path or "\n" in path or "\r" in path:
        raise InstallError(f"desktop entries cannot launch {path!r}")
    path = re.sub(r'(["`$\\])', r"\\\1", path).replace("%", "%%")
    escaped_path = path.replace("\\", "\\\\").replace("\t", r"\t")
    escaped_name = name.replace("\\", "\\\\")
    return f'[Desktop Entry]\nType=Application\nName={escaped_name}\nExec="{escaped_path}"\n'
