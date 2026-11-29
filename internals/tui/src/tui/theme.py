from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from re import fullmatch
from tomllib import TOMLDecodeError, loads

__all__ = ["Theme", "load_theme"]


@dataclass(frozen=True, slots=True)
class Theme:
    accent: str = "default"
    foreground: str = "default"
    success: str = "green"
    error: str = "red"
    warning: str = "yellow"
    muted: str = "default"


def load_theme(home: Path | None = None) -> Theme:
    theme = Theme()
    try:
        root = Path.home() if home is None else home
    except RuntimeError:
        return theme

    section = _read_palette(root).get("tui")
    if not isinstance(section, dict):
        return theme

    table: Mapping[object, object] = section
    colors: dict[str, str] = {}
    for role in ("foreground", "accent", "muted", "success", "warning", "error"):
        color = _color(table.get(role))
        if color is None:
            return theme
        colors[role] = color
    return Theme(**colors)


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


def _color(value: object) -> str | None:
    if not isinstance(value, str):
        return None

    if not fullmatch(r"[0-9a-fA-F]{6}", value):
        return None

    return f"#{value}"
