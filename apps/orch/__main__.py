import subprocess
import sys
from pathlib import Path

from . import build, lint, packages


# the test build comes first, only it knows the test files
def _link_editor(app: str) -> None:
    link = Path("compile_commands.json")
    for preset in ("test", "release"):
        commands = build.folder(app, preset) / link
        if commands.is_file():
            link.unlink(missing_ok=True)
            link.symlink_to(commands.relative_to(Path.cwd()))
            return


def main() -> None:
    app = Path.cwd().name
    match sys.argv[1:]:
        case ["packages"]:
            packages.debian(app, dev=False)
            packages.git()
        case ["dev"]:
            packages.debian(app, dev=True)
            packages.git()
            packages.tar()
            build.configure(app, "test")
            _link_editor(app)
        case ["build"]:
            build.build(app, "release")
            _link_editor(app)
        case ["test"]:
            build.test(app, "test")
            _link_editor(app)
        case ["sanitizers"]:
            build.test(app, "asan")
            build.test(app, "ubsan")
        case ["lint"]:
            lint.lint(app)
        case command:
            raise SystemExit(f"unknown command: {' '.join(command)}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from error
