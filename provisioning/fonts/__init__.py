import tempfile
from pathlib import Path

from provisioning.engine.command import root
from provisioning.engine.receipt import read, record
from provisioning.engine.release import Release, fetch

__all__ = ["install"]

# every font on the system comes from the fonts release and lands here.
FONTS = Path("/usr/share/fonts/osyx")
# 2026-12-18
RELEASE = Release(
    "https://github.com/rccyx/osyx/releases/download/fonts/fonts.zip",
    "1fcef181fca9caf7ce04673699c093ee359426e18e3e87f151a6b047aeae0c52",
)
SUFFIXES = frozenset({".ttf", ".ttc", ".otf"})


def install() -> bool:
    receipt = read("fonts")
    fonts = receipt.get("fonts", [])
    if receipt.get("release") == [RELEASE.sha256] and all(
        Path(font).is_file() for font in fonts
    ):
        return False
    with tempfile.TemporaryDirectory() as scratch:
        unpacked = fetch(RELEASE, Path(scratch))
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
        record("fonts", {"release": [RELEASE.sha256], "fonts": _fonts(unpacked)})
    root("fc-cache", "-f", str(FONTS))
    return True


def _fonts(unpacked: Path) -> list[str]:
    return [
        str(FONTS / path.relative_to(unpacked))
        for path in unpacked.rglob("*")
        if path.is_file() and path.suffix.lower() in SUFFIXES
    ]
