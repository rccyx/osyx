from pathlib import Path

from .config import BACKGROUNDS_DIR, PALETTES_DIR, USER_FLAVORS

__all__ = ["palettes", "wallpaper"]


def palettes() -> dict[str, Path]:
    return {
        path.stem: path
        for directory in (PALETTES_DIR, USER_FLAVORS / "palettes")
        for path in directory.glob("*.toml")
        if path.stem.isprintable() and path.is_file()
    }


def wallpaper(name: str) -> Path:
    for directory in (USER_FLAVORS / "backgrounds", BACKGROUNDS_DIR):
        for extension in ("jpg", "png", "jpeg", "webp"):
            path = directory / f"{name}.{extension}"
            if path.is_file():
                return path.resolve()
    raise FileNotFoundError(f"background not found for flavor {name!r}")
