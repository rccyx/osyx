import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from .build import ROOT, build

JOBS = 2


def lint(app: str) -> None:
    source = ROOT / "apps" / app
    directory = build(app, "test")

    commands: list[list[str | Path]] = [
        ["python3", ROOT.parent / "internals/line_limits.py", source],
        [
            "cppcheck",
            "--check-level=exhaustive",
            "--enable=warning,performance,portability",
            "--error-exitcode=1",
            "--inline-suppr",
            "--quiet",
            "--library=qt",
            "--library=posix",
            f"--project={directory / 'compile_commands.json'}",
            f"--file-filter={source}/src/*.cpp",
        ],
    ]
    if qml := sorted(source.rglob("ui/**/*.qml")):
        design = sorted((ROOT / "design").rglob("*.qml"))
        imports = ["-I", source / "ui", "-I", ROOT]
        commands.append(["/usr/lib/qt6/bin/qmllint", *imports, *qml, *design])
    commands += [
        ["clang-tidy", "--quiet", "-p", directory, path]
        for folder in ("src", "tests")
        for path in sorted((source / folder).rglob("*.cpp"))
    ]

    with ThreadPoolExecutor(JOBS) as pool:
        codes = list(pool.map(_run, commands))
    if any(codes):
        raise SystemExit(f"{app} has lint errors")


def _run(command: list[str | Path]) -> int:
    return subprocess.run(command, cwd=ROOT, check=False).returncode
