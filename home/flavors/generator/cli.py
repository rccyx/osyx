from __future__ import annotations

import sys
from enum import IntEnum
from tomllib import TOMLDecodeError


class Exit(IntEnum):
    OK = 0
    FAILED = 1
    USAGE = 2


def main(args: list[str]) -> Exit:
    if not args:
        print("Usage: python3 generate.py <theme_name> [theme_name ...]")
        print("       python3 generate.py apply [rotate | <theme_name>]")
        return Exit.USAGE
    if args[0] == "apply" and len(args) > 2:
        print("Usage: generate.py apply [rotate | <theme_name>]", file=sys.stderr)
        return Exit.USAGE

    try:
        from . import apply, render
    except ModuleNotFoundError as error:
        if error.name != "jinja2":
            raise
        print("Error: Jinja2 not found. Install python3-jinja2.", file=sys.stderr)
        return Exit.FAILED

    try:
        if args[0] == "apply":
            apply.apply_theme(args[1] if len(args) == 2 else "")
        else:
            for theme in args:
                render.generate_theme(theme)
    except (render.ThemeError, OSError, TOMLDecodeError) as error:
        print(f"Error: {error}", file=sys.stderr)
        return Exit.FAILED

    return Exit.OK
