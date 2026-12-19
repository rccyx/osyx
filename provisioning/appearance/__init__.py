import shutil
import tempfile
from pathlib import Path

from provisioning.receipt import read, save
from provisioning.release import Release, fetch

# this will be removed when we don't need GTK, for example: replacing nautilus, or the gpg keyring app, etc
# but for now, I don't have these apps, so I have to rely on the ugly GTK to do it
__all__ = ["install", "uninstall"]

THEMES = Path.home() / ".local/share/themes"
THEME = "Catppuccin-Macchiato-Blue-Dark"
# the name OSYX configs reference, kept as a link to the upstream theme.
ALIAS = THEMES / "Catppuccin-Dark-Macchiato-BL-LB"
RELEASE = Release(
    "https://github.com/Fausto-Korpsvart/Catppuccin-GTK-Theme/releases/"
    "download/v1.0.1/Catppuccin-Macchiato.tar.xz",
    "1c924b33a95f7a27cb2cbdddbbd483977455719bb3a27889f9ed7b08bd3ec8e9",
)


def install() -> bool:
    changed = False
    target = THEMES / THEME
    if not (target / "gtk-3.0/gtk.css").is_file():
        save("appearance", {"gtk": [str(target)]})
        _unpack(target)
        changed = True
    if not ALIAS.exists() and not ALIAS.is_symlink():
        save("appearance", {"gtk": [str(ALIAS)]})
        ALIAS.symlink_to(THEME)
        changed = True
    return changed


def uninstall() -> None:
    for entry in reversed(read("appearance").get("gtk", [])):
        path = Path(entry)
        if path.is_symlink():
            path.unlink()
        elif path.is_dir():
            shutil.rmtree(path)


def _unpack(target: Path) -> None:
    with tempfile.TemporaryDirectory() as scratch:
        unpacked = fetch(RELEASE, Path(scratch))
        source = next((path for path in unpacked.rglob(THEME) if path.is_dir()), None)
        if source is None:
            raise ValueError(f"GTK release has no {THEME}")
        THEMES.mkdir(parents=True, exist_ok=True)
        shutil.copytree(source, target, symlinks=True, dirs_exist_ok=True)
