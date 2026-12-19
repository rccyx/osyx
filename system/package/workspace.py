import os
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from traceback import format_exception_only
from typing import Optional

ROOT = Path(__file__).resolve().parents[1]
COMPONENTS = {
    path.parent.parent.name: path.parent.parent
    for pattern in ("controls/*/src/main.c", "services/*/src/main.c", "vm/src/main.c")
    for path in ROOT.glob(pattern)
}
SERVICES = frozenset(unit.stem for unit in ROOT.glob("services/*/*.service"))


def select(directory: str) -> str:
    path = Path(directory).resolve()
    if path == ROOT:
        return "all"
    for name, component in COMPONENTS.items():
        if path.is_relative_to(component):
            return name
    raise SystemExit(f"not a component directory: {directory}")


def members(scope: str) -> tuple[str, ...]:
    return tuple(sorted(COMPONENTS)) if scope == "all" else (scope,)


def run(*command: str) -> None:
    subprocess.run(command, cwd=ROOT, check=True)


def configure(scope: str, profile: str) -> Path:
    build = ROOT / "build" / scope / profile
    run("cmake", "--preset", profile, "-B", str(build), f"-DCOMPONENT={scope}")
    return build


def build(scope: str, profile: str) -> Path:
    directory = configure(scope, profile)
    run("cmake", "--build", str(directory))
    return directory


def test(scope: str, profile: str) -> None:
    directory = build(scope, profile)
    run(
        "ctest", "--test-dir", str(directory), "--output-on-failure", "--no-tests=error"
    )


def sources(scope: str) -> list[Path]:
    directories = [COMPONENTS[name] for name in members(scope)]
    directories.extend((ROOT / "common", ROOT / "tests"))
    if scope == "battery":
        directories.append(COMPONENTS["efficiency"] / "src")
    return sorted(
        path
        for directory in directories
        for path in directory.rglob("*")
        if path.suffix in (".c", ".h") and path.is_file()
    )


def format_sources(scope: str, check: bool) -> None:
    flags = ("--dry-run", "--Werror") if check else ("-i",)
    run("clang-format", *flags, *map(str, sources(scope)))
    if scope == "all":
        options = ("--check",) if check else ()
        run("ruff", "format", *options, "package")


def compilation_database(build_directory: Path) -> None:
    link = ROOT / "compile_commands.json"
    target = (build_directory / "compile_commands.json").relative_to(ROOT)
    if link.is_symlink():
        if link.readlink() == target:
            return
        link.unlink()
    elif link.exists():
        raise SystemExit(f"refusing to replace {link}")
    link.symlink_to(target)


def require_user() -> None:
    if os.geteuid() == 0:
        raise SystemExit("run as your normal user")


@dataclass(frozen=True, slots=True)
class Destination:
    binary: Path
    unit: Optional[Path]


def destination(name: str) -> Destination:
    home = Path.home()
    config = Path(os.environ.get("XDG_CONFIG_HOME", ""))
    if not config.is_absolute():
        config = home / ".config"
    unit = config / "systemd/user" / f"{name}.service" if name in SERVICES else None
    folder = ".local/libexec/osyx" if unit and name != "secrets-sync" else ".local/bin"
    binary = home / folder / name
    for path in (binary, unit):
        if path and (path.is_symlink() or (path.exists() and not path.is_file())):
            raise ValueError(f"refusing to replace or remove {path}")
    expected = f"ExecStart=%h/{binary.relative_to(home)}"
    if unit and unit.exists() and expected not in unit.read_text().splitlines():
        raise ValueError(f"refusing to replace or remove {unit}")
    return Destination(binary, unit)


def cli(operation: Callable[[], None]) -> None:
    try:
        operation()
    except ExceptionGroup as group:
        messages = [
            " ".join(line.strip() for line in format_exception_only(error))
            for error in group.exceptions
        ]
        raise SystemExit("\n".join(messages)) from group
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error


def main() -> None:
    operation, directory = sys.argv[1:]
    scope = select(directory)
    match operation:
        case "f" | "fc":
            format_sources(scope, operation == "fc")
        case "b":
            build(scope, "release")
        case "t":
            test(scope, "test")
        case "s":
            for profile in ("asan", "ubsan"):
                test(scope, profile)
        case _:
            raise SystemExit(f"unknown operation: {operation}")


if __name__ == "__main__":
    cli(main)
