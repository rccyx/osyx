import hashlib
import os
import shutil
from pathlib import Path

from provisioning.command import probe, query, run
from provisioning.receipt import read, save

__all__ = ["install", "uninstall"]

SOURCE = Path(__file__).resolve().parents[2] / "home"
HOME = Path.home()
PERSONAL = ".config/osyx/mise.toml"
CONFIG = Path(os.environ.get("XDG_CONFIG_HOME") or HOME / ".config")
# where the flavors generator renders the first theme.
RENDERED = (CONFIG, HOME / "flavors")


def install() -> bool:
    changed = _copy(_tracked())
    if not (HOME / "flavors/theme-names.toml").is_file():
        _generate()
        changed = True
    if os.environ.get("OSYX_PERSONAL") == "yes":
        changed = _personal() or changed
    return changed


def uninstall() -> None:
    receipt = read("home")
    for entry in receipt.get("generated", []):
        _remove(Path(entry))
    for entry in receipt.get("copied", []):
        relative, fingerprint = entry.rsplit("\t", 1)
        target = HOME / relative
        # a file edited since it was copied belongs to the user now.
        if _fingerprint(target) == fingerprint:
            _remove(target)
    _prune(receipt.get("copied", []))


def _tracked() -> list[str]:
    listed = query("git", "-C", str(SOURCE), "ls-files", "-z", "--", ".")
    return [path for path in listed.split("\0") if path and path != PERSONAL]


def _copy(paths: list[str]) -> bool:
    missing = [
        path
        for path in paths
        if not (HOME / path).exists() and not (HOME / path).is_symlink()
    ]
    copied: list[str] = []
    try:
        for path in missing:
            target = HOME / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(SOURCE / path, target, follow_symlinks=False)
            copied.append(f"{path}\t{_fingerprint(target)}")
    finally:
        save("home", {"copied": copied})
    return bool(missing)


def _generate() -> None:
    before = _files()
    try:
        run("/usr/bin/python3", str(HOME / "flavors/generate.py"), "cinnabar")
    finally:
        save("home", {"generated": sorted(_files() - before)})


def _personal() -> bool:
    personal = HOME / PERSONAL
    changed = not personal.is_file() and _copy([PERSONAL])
    link = CONFIG / "mise/conf.d/personal.toml"
    if not (link.exists() and link.samefile(personal)):
        link.parent.mkdir(parents=True, exist_ok=True)
        link.unlink(missing_ok=True)
        link.symlink_to(personal)
        save("home", {"generated": [str(link)]})
        changed = True
    # mise checks the tools itself, and prints nothing when they're all there.
    if probe("mise", "-C", str(HOME), "ls", "--missing", "--quiet").stdout.strip():
        run("mise", "-C", str(HOME), "install")
        changed = True
    return changed


def _files() -> set[str]:
    return {
        str(path)
        for directory in RENDERED
        if directory.is_dir()
        for path in directory.rglob("*")
        if path.is_file() or path.is_symlink()
    }


def _fingerprint(path: Path) -> str:
    if path.is_symlink():
        return f"link:{os.readlink(path)}"
    if path.is_file():
        return hashlib.sha256(path.read_bytes()).hexdigest()
    return "absent"


def _remove(path: Path) -> None:
    if path.is_symlink() or path.is_file():
        path.unlink()


def _prune(entries: list[str]) -> None:
    """Remove directories the copy created once nothing is left in them."""
    parents = {
        parent
        for entry in entries
        for parent in (HOME / entry.rsplit("\t", 1)[0]).parents
        if parent != HOME and parent.is_relative_to(HOME)
    }
    # reverse order visits a child before the parent it sits in.
    for directory in sorted(parents, reverse=True):
        if directory.is_dir() and not any(directory.iterdir()):
            directory.rmdir()
