from argparse import ArgumentParser, Namespace

from tui import console

from .render import ThemeError, generate_theme


class Arguments(Namespace):
    themes: list[str]


def main(args: list[str]) -> int:
    parser = ArgumentParser(description="Render OSYX flavor templates")
    parser.add_argument("themes", metavar="theme", nargs="+")
    options = parser.parse_args(args, namespace=Arguments())
    for theme in options.themes:
        try:
            generate_theme(theme)
        except ThemeError as exc:
            console.error(str(exc))
            return 1

    return 0
