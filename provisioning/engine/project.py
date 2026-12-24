import tempfile
from dataclasses import dataclass
from pathlib import Path

from provisioning.engine.command import query, run
from provisioning.engine.receipt import read, save

__all__ = ["Project", "install", "uninstall"]

SHA_LENGTH = 40


@dataclass(frozen=True, slots=True)
class Project:
    """One of our own repos, installed by its own installer. The ref is a branch or a commit."""

    name: str
    url: str
    ref: str
    installer: tuple[str, ...]
    uninstaller: tuple[str, ...]


def install(project: Project) -> bool:
    commit = _commit(project)
    if read(project.name).get("commit", [])[-1:] == [commit]:
        return False
    _inside(project, project.installer)
    save(project.name, {"commit": [commit]})
    return True


def uninstall(project: Project) -> None:
    _inside(project, project.uninstaller)


def _commit(project: Project) -> str:
    """The commit a branch points at right now. A commit is already one."""
    if len(project.ref) == SHA_LENGTH:
        return project.ref
    found = query("git", "ls-remote", project.url, f"refs/heads/{project.ref}")
    if not found:
        raise ValueError(f"{project.name} has no branch {project.ref}")
    return found.split()[0]


def _inside(project: Project, command: tuple[str, ...]) -> None:
    with tempfile.TemporaryDirectory() as scratch:
        checkout = Path(scratch)
        run("git", "init", "--quiet", cwd=checkout)
        run(
            *("git", "fetch", "--progress", "--depth", "1"),
            *(project.url, project.ref),
            cwd=checkout,
        )
        run("git", "checkout", "--quiet", "FETCH_HEAD", cwd=checkout)
        run(*command, cwd=checkout)
