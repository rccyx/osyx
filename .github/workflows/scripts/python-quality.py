import os
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CONFIG = ROOT / "pyproject.toml"


@dataclass(frozen=True)
class Scope:
    root: Path
    files: tuple[Path, ...]

    @property
    def import_roots(self) -> tuple[Path, ...]:
        src = self.root / "src"
        return (src, self.root) if src.is_dir() else (self.root,)


def _files() -> list[Path]:
    output = subprocess.check_output(
        [
            "git",
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "*.py",
            "*.pyi",
        ],
        cwd=ROOT,
    )
    paths = {ROOT / os.fsdecode(path) for path in output.split(b"\0") if path}
    return sorted(path for path in paths if path.is_file() and not path.is_symlink())


def _project_root(file: Path) -> Path | None:
    for directory in file.parents:
        if directory == ROOT:
            break
        if (directory / "pyproject.toml").is_file() or (directory / "src").is_dir():
            return directory
    return None


def _scope_root(file: Path) -> Path:
    if project := _project_root(file):
        return project
    if file.is_relative_to(ROOT / "src"):
        return ROOT

    for directory in file.parents:
        if directory == ROOT:
            break
        if directory.name == "tests":
            return directory.parent

    directory = file.parent
    while directory != ROOT and (
        (directory / "__init__.py").is_file() or (directory / "__init__.pyi").is_file()
    ):
        directory = directory.parent
    return directory


def _scopes() -> list[Scope]:
    grouped: dict[Path, list[Path]] = {}
    for file in _files():
        grouped.setdefault(_scope_root(file), []).append(file)
    return [Scope(root, tuple(files)) for root, files in sorted(grouped.items())]


def _test_commands(scope: Scope) -> list[list[str]]:
    directories = {
        parent
        for file in scope.files
        if file.name.startswith("test") and file.suffix == ".py"
        for parent in file.parents
        if parent.name == "tests" and parent.is_relative_to(scope.root)
    }
    return [
        [sys.executable, "-B", "-m", "unittest", "discover", "-s", str(path), "-v"]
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
            # mypy cannot accept both a stub and its implementation in one run.
            mypy_files = [
                str(file)
                for file in scope.files
                if file.suffix != ".py" or file.with_suffix(".pyi") not in scope.files
            ]
            mypy = ["mypy", "--config-file", str(CONFIG)]
            implementations = [
                [*mypy, str(file)]
                for file in scope.files
                if file.suffix == ".py" and file.with_suffix(".pyi") in scope.files
            ]
            return [
                [*ruff_check, *files],
                [*mypy, *mypy_files],
                *implementations,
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


def _run(mode: str, scope: Scope) -> int:
    import_path = os.pathsep.join(str(path) for path in scope.import_roots)
    environment = {
        **os.environ,
        "MYPYPATH": import_path,
        "PYTHONPATH": import_path,
    }
    status = 0
    for command in _commands(mode, scope):
        print(f"[{command[0]}] {scope.root.relative_to(ROOT)}", flush=True)
        completed = subprocess.run(
            command,
            cwd=scope.root,
            env=environment,
            check=False,
        )
        if completed.returncode != 0:
            status = 1
    return status


def main() -> int:
    if len(sys.argv) != 2 or sys.argv[1] not in (
        "format",
        "check-format",
        "lint",
        "test",
    ):
        print(
            "usage: python-quality.py {format|check-format|lint|test}",
            file=sys.stderr,
        )
        return 2

    status = 0
    for scope in _scopes():
        if _run(sys.argv[1], scope):
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
