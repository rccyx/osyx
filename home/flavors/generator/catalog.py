from pathlib import Path
from tomllib import TOMLDecodeError
from typing import Optional

from .config import DEFAULT_TEXTURE, THEMES_DIR, USER_THEMES_DIR
from .palette import load_toml

__all__ = ["flavors", "palette", "texture", "wallpaper"]

_BACKGROUND_EXTENSIONS = ("jpg", "png", "jpeg", "webp")


def flavors() -> dict[str, Path]:
    catalog = _folders(THEMES_DIR, validate=False)
    catalog.update(_folders(USER_THEMES_DIR, validate=True))
    return catalog


def palette(folder: Path) -> Path:
    return folder / "desktop.toml"


def _folders(directory: Path, *, validate: bool) -> dict[str, Path]:
    return {
        path.name: path
        for path in sorted(directory.glob("*"))
        if path.name.isprintable()
        and palette(path).is_file()
        and (not validate or _valid_palette(palette(path)))
    }


def _valid_palette(path: Path) -> bool:
    try:
        load_toml(path)
    except (OSError, TOMLDecodeError, UnicodeError):
        return False
    return True


def texture(folder: Path) -> Path:
    path = folder / "texture.glsl"
    return path.resolve() if path.is_file() else DEFAULT_TEXTURE


def wallpaper(folder: Path) -> Optional[Path]:
    for extension in _BACKGROUND_EXTENSIONS:
        path = folder / f"background.{extension}"
        if path.is_file():
            return path.resolve()

    return None
