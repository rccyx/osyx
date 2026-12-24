import shutil
from pathlib import Path

from provisioning.engine.command import root

__all__ = ["install"]

BRAND = Path(__file__).resolve().parents[3] / "brand"
HICOLOR = Path("/usr/share/icons/hicolor")


def install() -> bool:
    stale = {
        source: target
        for source, target in _icons().items()
        if not target.is_file() or target.read_bytes() != source.read_bytes()
    }
    for source, target in stale.items():
        root("install", "-D", "-m644", str(source), str(target))
    if stale:
        _refresh()
    return bool(stale)


def _icons() -> dict[Path, Path]:
    """Map every brand icon to the hicolor path LOGO=osyx resolves to."""
    icons = {
        png: HICOLOR / f"{size}x{size}/apps/osyx.png"
        for png in sorted((BRAND / "png/white").glob("icon-*.png"))
        for size in (png.stem.removeprefix("icon-"),)
    }
    icons[BRAND / "svg/white/icon.svg"] = HICOLOR / "scalable/apps/osyx.svg"
    icons[BRAND / "svg/symbolic/icon.svg"] = HICOLOR / "symbolic/apps/osyx-symbolic.svg"
    return icons


def _refresh() -> None:
    if shutil.which("gtk-update-icon-cache") and (HICOLOR / "index.theme").is_file():
        root("gtk-update-icon-cache", "-f", "-t", str(HICOLOR))
