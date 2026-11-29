from __future__ import annotations

import os
import sys
from collections.abc import Mapping, Sequence
from contextlib import AbstractContextManager
from dataclasses import dataclass
from enum import StrEnum
from pathlib import Path
from typing import cast

from rich.console import Console as RichConsole
from rich.rule import Rule
from rich.table import Table
from rich.text import Text
from rich.theme import Theme as RichTheme

from .progress import Progress, Task
from .theme import load_theme

__all__ = ["Console", "Row", "State", "console"]


class State(StrEnum):
    AVAILABLE = "available"
    CACHED = "cached"
    PENDING = "pending"
    REMOVE = "remove"
    UNCHANGED = "unchanged"
    UPDATE = "update"


@dataclass(frozen=True, slots=True)
class Row:
    name: str
    state: State


@dataclass(frozen=True, slots=True)
class RowStyle:
    marker: str
    color: str


_ROW_STYLES: Mapping[State, RowStyle] = {
    State.AVAILABLE: RowStyle("✓", "success"),
    State.CACHED: RowStyle("✓", "success"),
    State.PENDING: RowStyle("+", "accent"),
    State.REMOVE: RowStyle("-", "warning"),
    State.UNCHANGED: RowStyle("·", "muted"),
    State.UPDATE: RowStyle("↑", "accent"),
}


def _interactive() -> bool:
    return (
        cast(bool, sys.stderr.isatty())
        and os.environ.get("TERM") not in {"dumb", "unknown"}
        and not os.environ.get("CI")
    )


def _console(home: Path | None) -> RichConsole:
    theme = load_theme(home)
    return RichConsole(
        stderr=True,
        markup=False,
        emoji=False,
        highlight=False,
        theme=RichTheme(
            {
                "accent": theme.accent,
                "heading": f"bold {theme.accent}",
                "foreground": theme.foreground,
                "success": theme.success,
                "error": theme.error,
                "warning": theme.warning,
                "muted": theme.muted,
                "progress.elapsed": theme.muted,
            }
        ),
    )


class Console:
    def __init__(self, home: Path | None = None, *, plain: bool = False) -> None:
        self._rich = None if plain or not _interactive() else _console(home)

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

    def counts(self, title: str, counts: Mapping[str, int]) -> None:
        if self._rich is None:
            self.section(title)
            for name, count in counts.items():
                self.info(f"  {name}: {count}")
            return

        table = Table(title=title, box=None, title_style="heading")
        table.add_column("Manager", header_style="heading", style="foreground")
        table.add_column(
            "Count", header_style="heading", justify="right", style="foreground"
        )
        for name, count in counts.items():
            table.add_row(name, str(count))
        self._rich.print(table)

    def summary(self, message: str) -> None:
        if self._rich is not None:
            self._rich.print(Rule(style="muted"))
        self._write(message, "heading")

    def status(self, title: str) -> AbstractContextManager[Progress]:
        return self.progress(title, total=None)

    def progress(
        self, title: str, total: int | None
    ) -> AbstractContextManager[Progress]:
        return Progress(Task(title, total), self._rich).run()

    def confirm(self, prompt: str, *, default: bool = False) -> bool:
        if not cast(bool, sys.stdin.isatty()):
            return False

        options = "[Y/n]" if default else "[y/N]"
        while True:
            self._write(f"{prompt} {options}", "accent")
            answer = cast(str, sys.stdin.readline())
            if not answer:
                return False

            match answer.strip().lower():
                case "":
                    return default
                case "y" | "yes":
                    return True
                case "n" | "no":
                    return False
                case _:
                    self.warning("Enter yes or no")

    def _write(self, message: str, style: str) -> None:
        if self._rich is None:
            print(message, file=sys.stderr, flush=True)
            return

        self._rich.print(Text(message, style=style))

    def _rows(self, rows: Sequence[Row]) -> None:
        if self._rich is None:
            for row in rows:
                self.info(f"  {row.name} [{row.state}]")
            return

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


console = Console()
