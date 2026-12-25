import shutil
import tempfile
from pathlib import Path

from provisioning.engine.release import Release, fetch

# just in case you use gtk
__all__ = ["install"]

THEMES = Path.home() / ".local/share/themes"
THEME = "Catppuccin-Macchiato-Blue-Dark"

ALIAS = (
    THEMES / "Catppuccin-Dark-Macchiato-BL-LB"
)  # we use this till we can get rid of GTK for good on base, but just in case, your gtk looks good
# 1.0.1, 2026-06-22
RELEASE = Release(
    "https://github.com/Fausto-Korpsvart/Catppuccin-GTK-Theme/releases/"
    "download/v1.0.1/Catppuccin-Macchiato.tar.xz",
    "1c924b33a95f7a27cb2cbdddbbd483977455719bb3a27889f9ed7b08bd3ec8e9",
)


def install() -> bool:
    changed = False
    target = THEMES / THEME
    if not (target / "gtk-3.0/gtk.css").is_file():
        _unpack(target)
        changed = True
    if not ALIAS.exists() and not ALIAS.is_symlink():
        ALIAS.symlink_to(THEME)
        changed = True
    return changed


def _unpack(target: Path) -> None:
    with tempfile.TemporaryDirectory() as scratch:
        unpacked = fetch(RELEASE, Path(scratch))
        source = next((path for path in unpacked.rglob(THEME) if path.is_dir()), None)
        if source is None:
            raise ValueError(f"GTK release has no {THEME}")
        THEMES.mkdir(parents=True, exist_ok=True)
        shutil.copytree(source, target, symlinks=True, dirs_exist_ok=True)
