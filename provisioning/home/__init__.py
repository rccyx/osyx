import shutil
from pathlib import Path

from provisioning.engine.command import query, run

__all__ = ["install"]

SOURCE = Path(__file__).resolve().parents[2] / "home"
HOME = Path.home()


# home files are config. They're copied when missing and never overwritten,
# so whatever the user changes stays theirs.
def install() -> bool:
    changed = _copy(_tracked())
    if not (HOME / "flavors/theme-names.toml").is_file():
        # init leaves alone any theme file the machine already has.
        run("/usr/bin/python3", str(HOME / "flavors/generate.py"), "init", "cinnabar")
        changed = True
    return changed


def _tracked() -> list[str]:
    listed = query(
        "git", "-C", str(SOURCE), "ls-files", "-z", "--", ".", ":!flavors/tests"
    )
    return [path for path in listed.split("\0") if path]


def _copy(paths: list[str]) -> bool:
    missing = [
        path
        for path in paths
        if not (HOME / path).exists() and not (HOME / path).is_symlink()
    ]
    for path in missing:
        target = HOME / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(SOURCE / path, target, follow_symlinks=False)
    return bool(missing)
