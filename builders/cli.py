import argparse
import subprocess
import tarfile
from collections.abc import Callable
from dataclasses import dataclass
from typing import cast

from tui import console

from builders.cache import locked, workspace
from builders.gcc_builder import build as gcc
from builders.host import check_host
from builders.hypr_builder import build as hypr


@dataclass(frozen=True)
class Target:
    plan: Callable[[], None]
    apply: Callable[[], None]
    doctor: Callable[[], None]
    destroy: Callable[[], None]


TARGETS = {
    "gcc": Target(gcc.plan, gcc.apply, gcc.doctor, gcc.remove),
    "hypr": Target(hypr.plan, hypr.apply, hypr.doctor, hypr.remove),
}


class Arguments(argparse.Namespace):
    action: str
    target: str
    yes: bool


def main() -> int:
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
    except (
        OSError,
        ValueError,
        RuntimeError,
        subprocess.SubprocessError,
        tarfile.TarError,
    ) as exc:
        console.error(f"builders: {exc}")
        return 1
    except KeyboardInterrupt:
        return 130
    return 0
