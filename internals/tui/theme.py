from collections.abc import Mapping
from dataclasses import dataclass, replace
from pathlib import Path
from re import fullmatch
from tomllib import TOMLDecodeError, loads

__all__ = ["Theme", "load_theme"]


@dataclass(frozen=True, slots=True)
class Theme:
    accent: str = "cyan"
    foreground: str = "default"
    success: str = "green"
    error: str = "red"
    warning: str = "yellow"
    muted: str = "dim"


def load_theme(home: Path | None = None) -> Theme:
    if home is None:
        home = Path.home()

    palette = _read_palette(home)
    theme = Theme()
    return replace(
        theme,
        accent=_color(palette.get("mako"), "border") or theme.accent,
        foreground=_color(palette.get("kitty"), "fg") or theme.foreground,
        success=_color(palette.get("starship"), "success") or theme.success,
        error=_color(palette.get("starship"), "error") or theme.error,
    )


def _read_palette(home: Path) -> Mapping[str, object]:
    try:
        flavor = (home / ".cache/theme.current").read_text(encoding="utf-8").strip()
        if not fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]*", flavor):
            return {}

        source = home / "flavors/palettes" / f"{flavor}.toml"
        palette: Mapping[str, object] = loads(source.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, TOMLDecodeError):
        return {}

    return palette


def _color(section: object, key: str) -> str | None:
    if not isinstance(section, dict):
        return None

    table: Mapping[object, object] = section
    value = table.get(key)
    if not isinstance(value, str):
        return None

    hex_color = value.removeprefix("#")
    if not fullmatch(r"[0-9a-fA-F]{6}", hex_color):
        return None

    return f"#{hex_color}"
