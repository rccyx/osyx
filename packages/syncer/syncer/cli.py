from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path
from typing import Literal, assert_never

from tui import console

from syncer.commands import cmd_backup, cmd_diff, cmd_restore, cmd_status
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
        sys.exit(_execute(args))
    except subprocess.CalledProcessError as exc:
        console.error(describe_failure(exc))
        sys.exit(1)
    except (OSError, ValueError) as exc:
        console.error(str(exc))
        sys.exit(1)


def _execute(args: Arguments) -> int:
    match args.cmd:
        case "backup":
            return cmd_backup(args.pkg_dir)
        case "restore":
            return cmd_restore(
                args.pkg_dir,
                RestoreOptions(
                    dry=args.dry_run,
                    strict=args.strict,
                    no_apt_update=args.no_apt_update,
                ),
            )
        case "diff":
            return cmd_diff(args.pkg_dir)
        case "status":
            return cmd_status(args.pkg_dir)
        case _:
            assert_never(args.cmd)
