from __future__ import annotations

import os
import sys
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from enum import StrEnum
from typing import Optional, cast

from rich.console import Console as RichConsole
from rich.table import Table
from rich.text import Text
from rich.theme import Theme as RichTheme

from .theme import Theme, ThemeFile, theme_path

__all__ = ["Row", "State", "console"]


class State(StrEnum):
    CACHED = "cached"
    PENDING = "pending"
    UNCHANGED = "unchanged"


@dataclass(frozen=True, slots=True)
class Row:
    name: str
    state: State


@dataclass(frozen=True, slots=True)
class RowStyle:
    marker: str
    color: str


_ROW_STYLES: Mapping[State, RowStyle] = {
    State.CACHED: RowStyle("✓", "success"),
    State.PENDING: RowStyle("+", "accent"),
    State.UNCHANGED: RowStyle("·", "muted"),
}


def _interactive() -> bool:
    return (
        cast(bool, sys.stderr.isatty())
        and os.environ.get("TERM") not in {"dumb", "unknown"}
        and not os.environ.get("CI")
    )


def _rich_theme(theme: Theme) -> RichTheme:
    return RichTheme(
        {
            "accent": theme.accent,
            "heading": f"bold {theme.accent}",
            "foreground": theme.foreground,
            "success": theme.success,
            "error": theme.error,
            "warning": theme.warning,
            "muted": theme.muted,
        }
    )


class Console:
    def __init__(self) -> None:
        self._theme_file = ThemeFile(theme_path())
        # a fresh machine has no theme until the home block copies one
        self._rich = (
            RichConsole(stderr=True, markup=False, emoji=False, highlight=False)
            if _interactive() and self._theme_file.path.is_file()
            else None
        )
        self._theme: Optional[Theme] = None

    def heading(self, title: str) -> None:
        self._write(title, "heading")

    def section(self, title: str) -> None:
        self._write(f"\n{title}", "accent")

    def info(self, message: str) -> None:
        self._write(message, "foreground")

    def success(self, message: str) -> None:
        prefix = "✓" if self._rich is not None else "[ok]"
        self._write(f"{prefix} {message}", "success")

    def warning(self, message: str) -> None:
        prefix = "!" if self._rich is not None else "[warning]"
        self._write(f"{prefix} {message}", "warning")

    def error(self, message: str) -> None:
        prefix = "✗" if self._rich is not None else "[error]"
        self._write(f"{prefix} {message}", "error")

    def plan(self, title: str, sections: Mapping[str, Sequence[Row]]) -> None:
        self.heading(title)
        for name, rows in sections.items():
            self.section(name)
            self._rows(rows)

    def _write(self, message: str, style: str) -> None:
        if self._rich is None:
            print(message, file=sys.stderr, flush=True)
            return

        self._refresh()
        self._rich.print(Text(message, style=style))

    def _rows(self, rows: Sequence[Row]) -> None:
        if self._rich is None:
            for row in rows:
                self.info(f"  {row.name} [{row.state}]")
            return

        self._refresh()
        table = Table.grid(padding=(0, 1), expand=True)
        table.add_column(width=1)
        table.add_column(ratio=1, overflow="fold")
        table.add_column(justify="right", no_wrap=True)

        for row in rows:
            style = _ROW_STYLES[row.state]
            table.add_row(
                Text(style.marker, style=style.color),
                Text(row.name, style="foreground"),
                Text(row.state, style=style.color),
            )

        self._rich.print(table)

    def _refresh(self) -> None:
        if self._rich is None:
            return
        theme = self._theme_file.current()
        if theme == self._theme:
            return
        if self._theme is not None:
            self._rich.pop_theme()
        self._rich.push_theme(_rich_theme(theme))
        self._theme = theme


console = Console()
