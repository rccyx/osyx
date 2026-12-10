import os
import sys
from importlib.util import find_spec
from pathlib import Path

from builders import Exit


def main() -> Exit:
    if find_spec("tui") is not None:
        from builders.cli import main as build

        return build()

    environment = Path(__file__).resolve().parents[1] / ".venv"
    python = environment / "bin/python"
    if os.geteuid() != 0 and Path(sys.executable) != python and python.is_file():
        os.execv(python, [str(python), *sys.orig_argv[1:]])

    print(
        "builders: tui is unavailable. Run just install-python-deps from the repo root.",
        file=sys.stderr,
    )
    return Exit.FAILED


if __name__ == "__main__":
    raise SystemExit(main())
