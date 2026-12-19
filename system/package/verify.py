import filecmp
import os
import stat
import sys
import tempfile
from pathlib import Path

from .install import stage
from .workspace import COMPONENTS, build, cli, destination, members, select


def verify_copy(source: Path, target: Path) -> None:
    mode = 0o644 if source.suffix == ".service" else 0o755
    if stat.S_IMODE(target.stat().st_mode) != mode:
        raise ValueError(f"invalid permissions on {target}")
    if not filecmp.cmp(source, target, shallow=False):
        raise ValueError(f"installed file differs from {source}: {target}")


def main() -> None:
    scope = select(sys.argv[1])
    directory = build(scope, "release")
    with tempfile.TemporaryDirectory() as home:
        os.environ["HOME"] = home
        os.environ["XDG_CONFIG_HOME"] = str(Path(home) / ".config")
        for name in members(scope):
            paths = destination(name)
            stage(paths, directory)
            if stage(paths, directory):
                raise ValueError(f"repeat install rewrote {name}")
            verify_copy(directory / name / name, paths.binary)
            if paths.unit:
                expected = f"ExecStart=%h/{paths.binary.relative_to(home)}"
                if expected not in paths.unit.read_text().splitlines():
                    raise ValueError(f"{paths.unit} must specify {expected}")
                verify_copy(COMPONENTS[name] / paths.unit.name, paths.unit)
            elif paths.binary != Path(home) / ".local/bin" / name:
                raise ValueError(f"unexpected command path: {paths.binary}")
            print(f"verified {name}")


if __name__ == "__main__":
    cli(main)
