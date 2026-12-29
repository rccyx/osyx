import os
import subprocess
import sys
from collections.abc import Iterator
from dataclasses import dataclass
from enum import IntEnum
from pathlib import Path

from tui import console


class Exit(IntEnum):
    OK = 0
    FAILED = 1
    USAGE = 2


ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "pyproject.toml"


@dataclass(frozen=True)
class Scope:
    root: Path
    files: tuple[Path, ...]

    @property
    def import_roots(self) -> tuple[Path, ...]:
        src = self.root / "src"
        if src.is_dir():
            return src, self.root
        if (self.root / "__init__.py").is_file():
            return (self.root.parent,)
        return (self.root,)


def _files(*patterns: str) -> list[Path]:
    output = subprocess.check_output(
        [
            "git",
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            *patterns,
        ],
        cwd=ROOT,
    )
    paths = {ROOT / os.fsdecode(path) for path in output.split(b"\0") if path}
    return sorted(path for path in paths if path.is_file() and not path.is_symlink())


def _scopes() -> list[Scope]:
    roots = {
        manifest.parent for manifest in _files("pyproject.toml", "**/pyproject.toml")
    }
    grouped: dict[Path, list[Path]] = {}
    for file in _files("*.py", "*.pyi"):
        root = next(parent for parent in file.parents if parent in roots)
        grouped.setdefault(root, []).append(file)
    return [
        Scope(root, tuple(source_files))
        for root, source_files in sorted(grouped.items())
    ]


def _program(file: Path) -> Path:
    folders = file.relative_to(ROOT).parents
    return next(
        (
            folder
            for folder in folders
            if folder.name and not folder.name.isidentifier()
        ),
        Path(),
    )


def _mypy_commands(scope: Scope) -> list[list[str]]:
    mypy = ["mypy", "--config-file", str(CONFIG)]
    programs: dict[Path, list[str]] = {}
    implementations: list[list[str]] = []
    for file in scope.files:
        # mypy cannot accept both a stub and its implementation in one run.
        if file.suffix == ".py" and file.with_suffix(".pyi") in scope.files:
            implementations.append([*mypy, str(file)])
        else:
            programs.setdefault(_program(file), []).append(str(file))
    return [*([*mypy, *files] for files in programs.values()), *implementations]


def _test_commands(scope: Scope) -> list[list[str]]:
    directories = {
        parent
        for file in scope.files
        if file.name.startswith("test") and file.suffix == ".py"
        for parent in file.parents
        if parent.name == "tests" and parent.is_relative_to(scope.root)
    }
    return [
        [sys.executable, "-B", "-m", "pytest", "-c", str(CONFIG), str(path)]
        for path in sorted(directories)
    ]


def _commands(mode: str, scope: Scope) -> list[list[str]]:
    files = [str(file) for file in scope.files]
    ruff_check = ["ruff", "check", "--config", str(CONFIG)]
    ruff_format = ["ruff", "format", "--config", str(CONFIG)]

    match mode:
        case "format":
            return [
                [*ruff_check, "--fix-only", *files],
                [*ruff_format, *files],
            ]
        case "check-format":
            return [[*ruff_format, "--check", *files]]
        case "lint":
            source_roots = ",".join(str(path) for path in scope.import_roots)
            return [
                [*ruff_check, *files],
                *_mypy_commands(scope),
                [
                    "pylint",
                    "--rcfile",
                    str(CONFIG),
                    "--source-roots",
                    source_roots,
                    *files,
                ],
            ]
        case "test":
            return _test_commands(scope)
        case _:
            raise ValueError(f"unknown command: {mode}")


def _checks(mode: str, scope: Scope) -> Iterator[subprocess.CompletedProcess[bytes]]:
    import_roots = scope.import_roots
    import_path = os.pathsep.join(str(path) for path in import_roots)
    environment = {
        **os.environ,
        "MYPYPATH": import_path,
        "PYTHONPATH": import_path,
    }
    for command in _commands(mode, scope):
        console.section(f"{Path(command[0]).name} · {scope.root.relative_to(ROOT)}")
        yield subprocess.run(
            command,
            cwd=import_roots[-1],
            env=environment,
            check=False,
        )


def main() -> Exit:
    if len(sys.argv) != 2 or sys.argv[1] not in (
        "format",
        "check-format",
        "lint",
        "test",
    ):
        console.error("usage: quality.py {format|check-format|lint|test}")
        return Exit.USAGE

    status = Exit.OK
    for scope in _scopes():
        for completed in _checks(sys.argv[1], scope):
            if completed.returncode != 0:
                status = Exit.FAILED
    return status


if __name__ == "__main__":
    sys.exit(main())
