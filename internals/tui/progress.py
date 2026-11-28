from __future__ import annotations

import sys
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from time import monotonic
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from rich.console import Console as RichConsole
    from rich.progress import Progress as RichProgress
    from rich.progress import TaskID

__all__ = ["Progress"]


@dataclass(frozen=True, slots=True)
class Task:
    title: str
    total: int | None


def _display(console: RichConsole, task: Task) -> RichProgress:
    from rich.progress import (
        BarColumn,
        ProgressColumn,
        SpinnerColumn,
        TextColumn,
        TimeElapsedColumn,
    )
    from rich.progress import Progress as RichProgress
    from rich.text import Text

    columns: list[ProgressColumn] = [
        SpinnerColumn(style="accent", finished_text=Text("✓", style="success")),
        TextColumn("{task.description}", style="foreground", markup=False),
    ]
    if task.total is not None:
        columns.extend(
            [
                BarColumn(
                    bar_width=18,
                    style="muted",
                    complete_style="accent",
                    finished_style="success",
                    pulse_style="accent",
                ),
                TextColumn(
                    "{task.completed:.0f}/{task.total:.0f}",
                    style="accent",
                    markup=False,
                ),
            ]
        )

    columns.append(TimeElapsedColumn())

    return RichProgress(
        *columns,
        console=console,
        transient=True,
        redirect_stdout=False,
        redirect_stderr=False,
    )


def _elapsed(started: float) -> str:
    seconds = int(monotonic() - started)
    return f"{seconds // 60:02d}m {seconds % 60:02d}s"


class Progress:
    def __init__(self, task: Task, console: RichConsole | None) -> None:
        if task.total is not None and task.total < 0:
            raise ValueError("task total must be nonnegative")

        self._task = task
        self._console = console
        self._completed = 0
        self._display: RichProgress | None = None
        self._id: TaskID | None = None

    def describe(self, message: str) -> None:
        if self._display is not None and self._id is not None:
            self._display.update(
                self._id, description=f"{self._task.title} · {message}"
            )
            return

        print(f"  {message}", file=sys.stderr, flush=True)

    def advance(self, count: int = 1) -> None:
        total = self._task.total
        if total is None:
            raise ValueError("indeterminate tasks cannot advance")

        completed = self._completed + count
        if count < 0 or completed > total:
            raise ValueError("progress must stay within the task total")

        self._completed = completed
        if self._display is not None and self._id is not None:
            self._display.update(self._id, completed=completed)

    @contextmanager
    def run(self) -> Iterator[Progress]:
        started = monotonic()
        if self._console is None:
            print(f"{self._task.title}...", file=sys.stderr, flush=True)
            yield self
        else:
            with _display(self._console, self._task) as display:
                self._display = display
                self._id = display.add_task(self._task.title, total=self._task.total)
                try:
                    yield self
                finally:
                    self._display = None
                    self._id = None

        self._finish(started)

    def _finish(self, started: float) -> None:
        total = self._task.total
        complete = total is None or self._completed == total
        fraction = "" if total is None else f" · {self._completed}/{total}"
        message = f"{self._task.title}{fraction} ({_elapsed(started)})"

        if self._console is None:
            prefix = "[ok]" if complete else "[stopped]"
            print(f"{prefix} {message}", file=sys.stderr, flush=True)
            return

        from rich.text import Text

        prefix = "✓" if complete else "!"
        style = "success" if complete else "warning"
        self._console.print(Text(f"{prefix} {message}", style=style))
