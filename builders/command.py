import os
import shlex
import subprocess
from collections.abc import Sequence
from dataclasses import dataclass, replace
from pathlib import Path
from typing import Optional

from tui import console

__all__ = ["Options", "matches", "query", "run"]

type Arg = str | Path


@dataclass(frozen=True)
class Options:
    cwd: Optional[Path] = None
    env: Optional[dict[str, str]] = None
    stdin: Optional[str] = None
    root: bool = False
    capture: bool = False


DEFAULT_OPTIONS = Options()


def run(argv: Sequence[Arg], options: Options = DEFAULT_OPTIONS) -> None:
    command = _argv(argv, options)
    console.info(f"[run] {shlex.join(command)}")
    _execute(command, options).check_returncode()


def query(argv: Sequence[Arg], options: Options = DEFAULT_OPTIONS) -> str:
    completed = _execute(_argv(argv, options), replace(options, capture=True))
    completed.check_returncode()
    return completed.stdout.strip()


def matches(argv: Sequence[Arg], options: Options = DEFAULT_OPTIONS) -> bool:
    completed = _execute(_argv(argv, options), replace(options, capture=True))
    if completed.returncode == 1:
        return False
    completed.check_returncode()
    return True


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
