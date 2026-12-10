from __future__ import annotations

import argparse
import os
import subprocess
from pathlib import Path
from typing import Literal, assert_never

from syncer.commands import backup, diff, restore, status
from syncer.execution import describe_failure
from syncer.managers import RestoreOptions

__all__ = ["DEFAULT_PKG_DIR", "main"]
DEFAULT_PKG_DIR = Path(os.environ.get("PACKAGES_DIR", str(Path.home() / "packages")))


class Arguments(argparse.Namespace):
    cmd: Literal["backup", "restore", "diff", "status"]
    pkg_dir: Path
    dry_run: bool
    strict: bool
    no_apt_update: bool


def main() -> None:
    p = argparse.ArgumentParser(prog="syncer")
    p.add_argument("--pkg-dir", type=Path, default=DEFAULT_PKG_DIR)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("backup")
    r = sub.add_parser("restore")
    r.add_argument("--dry-run", action="store_true")
    r.add_argument("--strict", action="store_true")
    r.add_argument("--no-apt-update", action="store_true")
    sub.add_parser("diff")
    sub.add_parser("status")
    args = p.parse_args(namespace=Arguments())
    try:
        _execute(args)
    except subprocess.CalledProcessError as exc:
        raise SystemExit(describe_failure(exc)) from exc
    except (OSError, ValueError) as exc:
        raise SystemExit(str(exc)) from exc


def _execute(args: Arguments) -> None:
    match args.cmd:
        case "backup":
            backup(args.pkg_dir)
        case "restore":
            restore(
                args.pkg_dir,
                RestoreOptions(
                    dry=args.dry_run,
                    strict=args.strict,
                    no_apt_update=args.no_apt_update,
                ),
            )
        case "diff":
            diff(args.pkg_dir)
        case "status":
            status(args.pkg_dir)
        case _:
            assert_never(args.cmd)
