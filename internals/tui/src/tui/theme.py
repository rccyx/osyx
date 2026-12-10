import os
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from re import fullmatch
from time import monotonic
from tomllib import TOMLDecodeError, loads
from typing import Optional

__all__ = ["Theme", "ThemeError", "ThemeFile", "load_theme", "theme_path"]

_REFRESH_INTERVAL = 0.25

_ROLES = ("foreground", "accent", "muted", "success", "warning", "error")


class ThemeError(Exception):
    pass


@dataclass(frozen=True, slots=True)
class Theme:
    foreground: str
    accent: str
    muted: str
    success: str
    warning: str
    error: str


def theme_path(home: Optional[Path] = None) -> Path:
    config = os.environ.get("XDG_CONFIG_HOME", "")
    if home is None and config.startswith("/"):
        return Path(config) / "osyx/tui/theme.toml"
    return (Path.home() if home is None else home) / ".config/osyx/tui/theme.toml"


def load_theme(path: Path) -> Theme:
    try:
        document: Mapping[str, object] = loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, TOMLDecodeError) as error:
        raise ThemeError(f"cannot read TUI theme {path}: {error}") from error

    section = document.get("theme")
    if len(document) != 1 or not isinstance(section, dict):
        raise ThemeError(f"{path}: [theme] requires exactly {', '.join(_ROLES)}")
    table: Mapping[object, object] = section
    if set(table) != set(_ROLES):
        raise ThemeError(f"{path}: [theme] requires exactly {', '.join(_ROLES)}")

    colors: dict[str, str] = {}
    for name in _ROLES:
        value = table.get(name)
        if not isinstance(value, str) or not fullmatch(r"#[0-9a-fA-F]{6}", value):
            raise ThemeError(f"{path}: theme.{name} must use #RRGGBB")
        colors[name] = value
    return Theme(**colors)


class ThemeFile:
    def __init__(self, path: Path) -> None:
        self._path = path
        self._checked = 0.0
        self._theme: Optional[Theme] = None

    @property
    def path(self) -> Path:
        return self._path

    def current(self) -> Theme:
        if self._theme is None or monotonic() - self._checked >= _REFRESH_INTERVAL:
            self._theme = load_theme(self._path)
            self._checked = monotonic()
        return self._theme
