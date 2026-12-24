from pathlib import Path
from tomllib import TOMLDecodeError
from typing import Optional

from .config import (
    BACKGROUNDS_DIR,
    PALETTES_DIR,
    USER_BACKGROUNDS_DIR,
    USER_DESKTOP_PALETTES_DIR,
)
from .palette import load_toml

__all__ = ["palettes", "wallpaper"]

_BACKGROUND_EXTENSIONS = ("jpg", "png", "jpeg", "webp")


def palettes() -> dict[str, Path]:
    catalog = _palette_files(PALETTES_DIR, validate=False)
    catalog.update(_palette_files(USER_DESKTOP_PALETTES_DIR, validate=True))
    return catalog


def _palette_files(directory: Path, *, validate: bool) -> dict[str, Path]:
    return {
        path.stem: path
        for path in sorted(directory.glob("*.toml"))
        if path.stem.isprintable()
        and path.is_file()
        and (not validate or _valid_palette(path))
    }


def _valid_palette(path: Path) -> bool:
    try:
        load_toml(path)
    except (OSError, TOMLDecodeError, UnicodeError):
        return False
    return True


def wallpaper(name: str) -> Optional[Path]:
    user_assets = _background_assets(USER_BACKGROUNDS_DIR, name)

    if user_assets:
        return _supported_background(user_assets)

    return _supported_background(_background_assets(BACKGROUNDS_DIR, name))


def _background_assets(directory: Path, name: str) -> list[Path]:
    if not directory.is_dir():
        return []

    return [
        path
        for path in sorted(directory.iterdir())
        if path.is_file() and path.stem == name
    ]


def _supported_background(paths: list[Path]) -> Optional[Path]:
    for extension in _BACKGROUND_EXTENSIONS:
        for path in paths:
            if path.suffix.lower() == f".{extension}":
                return path.resolve()

    return None
