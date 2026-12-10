import subprocess
from enum import IntEnum

from tui import console

from core import PreconditionError, ProvisionError
from engine import WorkerFailure, execute, parse

__all__ = ["main"]


class Exit(IntEnum):
    OK = 0
    FAILED = 1
    PRECONDITION = 2


def main() -> int:
    # provisioning runs before flavors has generated a theme.
    console.plain_without_theme()
    try:
        execute(parse())
    except WorkerFailure as error:
        if error.status > 0:
            return error.status
        _report(error)
        return Exit.FAILED
    except PreconditionError as error:
        _report(error)
        return Exit.PRECONDITION
    except (ProvisionError, OSError, subprocess.SubprocessError) as error:
        _report(error)
        return Exit.FAILED
    return Exit.OK


def _report(error: Exception) -> None:
    lines = [f"osyx: {error}"]
    cause = error.__cause__
    while cause is not None:
        lines.append(f"caused by: {cause}")
        cause = cause.__cause__
    console.error("\n".join(lines))


if __name__ == "__main__":
    raise SystemExit(main())
