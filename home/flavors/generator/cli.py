from __future__ import annotations

import sys
from tomllib import TOMLDecodeError


def main(args: list[str]) -> int:
    if not args:
        print("Usage: python3 generate.py <theme_name> [theme_name ...]")
        print("       python3 generate.py apply [rotate | <theme_name>]")
        return 1

    try:
        from .apply import apply_theme
        from .render import ThemeError, generate_theme
    except RuntimeError as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1

    try:
        if args[0] == "apply":
            if len(args) > 2:
                raise ThemeError("usage: generate.py apply [rotate | <theme_name>]")
            apply_theme(args[1] if len(args) == 2 else "")
            return 0
        for theme in args:
            generate_theme(theme)
    except (ThemeError, OSError, TOMLDecodeError) as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1

    return 0
