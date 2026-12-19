import shutil
from pathlib import Path

from provisioning.command import root
from provisioning.receipt import read, save

__all__ = ["install", "uninstall"]

BRAND = Path(__file__).resolve().parents[2] / "brand"
HICOLOR = Path("/usr/share/icons/hicolor")


def install() -> bool:
    icons = _icons()
    created = {
        str(parent)
        for target in icons.values()
        for parent in target.parents
        if parent.is_relative_to(HICOLOR) and not parent.exists()
    }
    save(
        "branding",
        {
            "icons": [str(target) for target in icons.values()],
            "directories": sorted(created),
        },
    )
    stale = {
        source: target
        for source, target in icons.items()
        if not target.is_file() or target.read_bytes() != source.read_bytes()
    }
    for source, target in stale.items():
        root("install", "-D", "-m644", str(source), str(target))
    if stale:
        _refresh()
    return bool(stale)


def uninstall() -> None:
    receipt = read("branding")
    icons = receipt.get("icons", [])
    if not icons:
        return
    root("rm", "-f", "--", *icons)
    # reverse order removes a size's apps folder before the size folder holding it.
    for directory in sorted(receipt.get("directories", []), reverse=True):
        if Path(directory).is_dir() and not any(Path(directory).iterdir()):
            root("rmdir", "--", directory)
    _refresh()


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
