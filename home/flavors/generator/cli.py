from __future__ import annotations

import sys
from enum import IntEnum
from tomllib import TOMLDecodeError

USAGE = """\
Usage: python3 generate.py <theme_name> [theme_name ...]
       python3 generate.py apply [rotate | <theme_name>]
       python3 generate.py init <theme_name>"""


class Exit(IntEnum):
    OK = 0
    FAILED = 1
    USAGE = 2


def _valid(args: list[str]) -> bool:
    if not args:
        return False
    if args[0] == "apply":
        return len(args) <= 2
    if args[0] == "init":
        return len(args) == 2
    return True


def main(args: list[str]) -> Exit:
    if not _valid(args):
        print(USAGE, file=sys.stderr if args else sys.stdout)
        return Exit.USAGE

    try:
        from . import apply, catalog, hooks, render
    except ModuleNotFoundError as error:
        if error.name != "jinja2":
            raise
        print("Error: Jinja2 not found. Install python3-jinja2.", file=sys.stderr)
        return Exit.FAILED

    try:
        if args[0] == "apply":
            apply.apply_theme(args[1] if len(args) == 2 else "")
        elif args[0] == "init":
            # first theme on a machine, so the user's own config wins
            render.generate_theme(args[1], keep=True)
            hooks.run_hooks(args[1], catalog.flavors()[args[1]])
        else:
            for theme in args:
                render.generate_theme(theme)
    except (render.ThemeError, OSError, TOMLDecodeError) as error:
        print(f"Error: {error}", file=sys.stderr)
        return Exit.FAILED

    return Exit.OK
