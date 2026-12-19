import json
import shlex
import subprocess
import sys
from typing import TypedDict

from .workspace import ROOT, cli, compilation_database, configure, select


class Compilation(TypedDict):
    command: str
    directory: str
    file: str


def analyze(entry: Compilation) -> list[str]:
    flags = shlex.split(entry["command"])[1:]
    flags[flags.index("-o") + 1] = "/dev/null"
    return ["gcc", *flags, "-fanalyzer"]


def main() -> None:
    scope = select(sys.argv[1])
    directory = configure(scope, "test")
    compilation_database(directory)
    entries: list[Compilation] = json.loads(
        (directory / "compile_commands.json").read_text()
    )
    sources = sorted({entry["file"] for entry in entries})
    commands = [
        *(["clang-tidy", "-p", str(directory), source] for source in sources),
        [
            "cppcheck",
            "--check-level=exhaustive",
            "--enable=warning,performance,portability",
            "--error-exitcode=1",
            "--quiet",
            f"--project={directory / 'compile_commands.json'}",
        ],
    ]
    if scope == "all":
        commands.extend(
            [
                ["ruff", "check", "package"],
                ["ruff", "format", "--check", "package"],
                [
                    "mypy",
                    "--strict",
                    "--no-namespace-packages",
                    "--no-explicit-package-bases",
                    "--cache-dir=.cache/mypy",
                    "package",
                ],
            ]
        )
    checks = [(command, str(ROOT)) for command in commands]
    checks.extend((analyze(entry), entry["directory"]) for entry in entries)
    errors: list[Exception] = []
    for command, directory_name in checks:
        try:
            subprocess.run(command, cwd=directory_name, check=True)
        except (OSError, subprocess.CalledProcessError) as error:
            error.add_note(f"analyze with {command[0]}")
            errors.append(error)
    if errors:
        raise ExceptionGroup("static analysis failed", errors)


if __name__ == "__main__":
    cli(main)
