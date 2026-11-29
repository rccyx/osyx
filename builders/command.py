import os
import shlex
import subprocess
from collections.abc import Sequence
from dataclasses import dataclass, replace
from pathlib import Path

from tui import console

__all__ = ["CommandError", "Options", "query", "run"]

type Arg = str | Path


class CommandError(RuntimeError):
    pass


@dataclass(frozen=True)
class Options:
    cwd: Path | None = None
    env: dict[str, str] | None = None
    stdin: str | None = None
    root: bool = False
    capture: bool = False


DEFAULT_OPTIONS = Options()


def run(argv: Sequence[Arg], options: Options = DEFAULT_OPTIONS) -> None:
    command = _argv(argv, options)
    console.info(f"[run] {shlex.join(command)}")
    _execute(command, options).check_returncode()


def query(argv: Sequence[Arg], options: Options = DEFAULT_OPTIONS) -> str | None:
    command = _argv(argv, options)
    completed = _execute(command, replace(options, capture=True))
    if completed.returncode:
        return None
    return completed.stdout.strip()


def _argv(argv: Sequence[Arg], options: Options) -> list[str]:
    command = [str(arg) for arg in argv]
    if options.root and os.geteuid() != 0:
        return ["sudo", "--", *command]
    return command


def _execute(command: list[str], options: Options) -> subprocess.CompletedProcess[str]:
    environment = {**os.environ, "LC_ALL": "C"}
    if options.env is not None:
        environment = {**options.env, "LC_ALL": "C"}
    return subprocess.run(
        command,
        cwd=options.cwd,
        env=environment,
        input=options.stdin,
        stdout=subprocess.PIPE if options.capture else None,
        stderr=subprocess.PIPE if options.capture else None,
        text=True,
        errors="surrogateescape",
        check=False,
    )
