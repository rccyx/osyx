import os
import shutil
from pathlib import Path

from provisioning.command import probe, query, run
from provisioning.receipt import save

__all__ = ["install", "uninstall"]

SOURCE = Path(__file__).resolve().parents[2] / "home"
HOME = Path.home()
PERSONAL = ".config/osyx/mise.toml"
CONFIG = Path(os.environ.get("XDG_CONFIG_HOME") or HOME / ".config")
LINK = CONFIG / "mise/conf.d/personal.toml"


# home files are config, like /etc/skel. they're copied when missing, never
# overwritten, and stay on uninstall for the user to keep or change.
def install() -> bool:
    changed = _copy(_tracked())
    if not (HOME / "flavors/theme-names.toml").is_file():
        # init leaves alone any theme file the machine already has.
        run("/usr/bin/python3", str(HOME / "flavors/generate.py"), "init", "cinnabar")
        changed = True
    if os.environ.get("OSYX_PERSONAL") == "yes":
        changed = _personal() or changed
    return changed


# only the link that feeds personal tools to mise goes, the files stay.
def uninstall() -> None:
    if LINK.is_symlink():
        LINK.unlink()


def _tracked() -> list[str]:
    listed = query("git", "-C", str(SOURCE), "ls-files", "-z", "--", ".")
    return [path for path in listed.split("\0") if path and path != PERSONAL]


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


def _personal() -> bool:
    personal = HOME / PERSONAL
    changed = not personal.is_file() and _copy([PERSONAL])
    if not (LINK.exists() and LINK.samefile(personal)):
        LINK.parent.mkdir(parents=True, exist_ok=True)
        LINK.unlink(missing_ok=True)
        LINK.symlink_to(personal)
        # the receipt is what makes uninstall run for this block at all.
        save("home", {"links": [str(LINK)]})
        changed = True
    # mise checks the tools itself, and prints nothing when they're all there.
    if probe("mise", "-C", str(HOME), "ls", "--missing", "--quiet").stdout.strip():
        run("mise", "-C", str(HOME), "install")
        changed = True
    return changed
