import shutil
import tempfile
from pathlib import Path

from provisioning.command import root
from provisioning.receipt import read, save
from provisioning.release import Release, fetch

__all__ = ["install", "uninstall"]

# every font on the system comes from the fonts release and lands here.
FONTS = Path("/usr/share/fonts/osyx")
RELEASE = Release(
    "https://github.com/rccyx/osyx/releases/download/fonts/fonts.zip",
    "1fcef181fca9caf7ce04673699c093ee359426e18e3e87f151a6b047aeae0c52",
)
SUFFIXES = frozenset({".ttf", ".ttc", ".otf"})


def install() -> bool:
    receipt = read("fonts")
    fonts = receipt.get("fonts", [])
    if RELEASE.sha256 in receipt.get("release", []) and all(
        Path(font).is_file() for font in fonts
    ):
        return False
    with tempfile.TemporaryDirectory() as scratch:
        unpacked = fetch(RELEASE, Path(scratch))
        save("fonts", {"release": [RELEASE.sha256], "fonts": _fonts(unpacked)})
        root("install", "-d", "-m755", str(FONTS))
        root(
            "rsync",
            "-rc",
            "--delete",
            "--chmod=D755,F644",
            "--perms",
            "--filter=P /thyx/***",
            "--include=*/",
            "--include=*.[tT][tT][fFcC]",
            "--include=*.[oO][tT][fF]",
            "--exclude=*",
            f"{unpacked}/",
            f"{FONTS}/",
        )
    root("fc-cache", "-f", str(FONTS))
    return True


def uninstall() -> None:
    fonts = read("fonts").get("fonts", [])
    if not fonts:
        return
    root("rm", "-f", "--", *fonts)
    if FONTS.is_dir():
        root("find", str(FONTS), "-depth", "-type", "d", "-empty", "-delete")
    if shutil.which("fc-cache"):
        root("fc-cache", "-f")


def _fonts(unpacked: Path) -> list[str]:
    return [
        str(FONTS / path.relative_to(unpacked))
        for path in unpacked.rglob("*")
        if path.is_file() and path.suffix.lower() in SUFFIXES
    ]
