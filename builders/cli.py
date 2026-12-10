import argparse
import subprocess
import tarfile
from collections.abc import Callable
from dataclasses import dataclass
from typing import cast

from tui import console

from builders import Exit, gcc_builder, hypr_builder
from builders.cache import locked, workspace
from builders.errors import BuildError
from builders.host import check_host


@dataclass(frozen=True)
class Target:
    plan: Callable[[], None]
    apply: Callable[[], None]
    doctor: Callable[[], None]
    destroy: Callable[[], None]


TARGETS = {
    "gcc": Target(
        gcc_builder.plan, gcc_builder.apply, gcc_builder.doctor, gcc_builder.remove
    ),
    "hypr": Target(
        hypr_builder.plan, hypr_builder.apply, hypr_builder.doctor, hypr_builder.remove
    ),
}


class Arguments(argparse.Namespace):
    action: str
    target: str
    yes: bool


def main() -> Exit:
    parser = argparse.ArgumentParser(description="OSYX native builders")
    parser.add_argument("action", choices=("plan", "apply", "doctor", "destroy"))
    parser.add_argument("target", choices=TARGETS)
    parser.add_argument("--yes", action="store_true", help="confirm host changes")
    args = cast(Arguments, parser.parse_args())
    target = TARGETS[args.target]
    actions = {
        "plan": target.plan,
        "apply": target.apply,
        "doctor": target.doctor,
        "destroy": target.destroy,
    }
    changes_host = args.action in ("apply", "destroy")
    if changes_host and not args.yes:
        parser.error(f"{args.action} requires --yes")
    try:
        check_host()
        console.heading(f"Builders · {args.action} {args.target}")
        if changes_host:
            with locked(workspace(args.target)):
                actions[args.action]()
        else:
            actions[args.action]()
    except subprocess.CalledProcessError as error:
        detail = cast(object, error.stderr)
        message = f"builders: {error}"
        if isinstance(detail, str) and detail.strip():
            message = f"{message}\n{detail.rstrip()}"
        console.error(message)
        return Exit.FAILED
    except (BuildError, OSError, subprocess.SubprocessError, tarfile.TarError) as error:
        console.error(f"builders: {error}")
        return Exit.FAILED
    return Exit.OK
