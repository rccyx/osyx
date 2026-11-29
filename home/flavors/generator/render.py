from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from jinja2 import (
    Environment,
    FileSystemLoader,
    StrictUndefined,
    TemplateError,
    Undefined,
)
from tui import console

from .config import OUTPUTS, PALETTES_DIR, ROOT_DIR, TEMPLATES_DIR, THEME_NAMES_FILE
from .palette import build_mapping, load_palette

__all__ = ["ThemeError", "generate_theme"]


@dataclass(frozen=True, kw_only=True)
class Template:
    name: str
    output: str
    variables: dict[str, str]


class ThemeError(Exception):
    pass


def generate_theme(theme_name: str) -> None:
    theme_file = PALETTES_DIR / f"{theme_name}.toml"

    if not theme_file.exists():
        raise ThemeError(f"theme file not found: {theme_file}")

    palette = load_palette(theme_file)
    mapping = build_mapping(palette)
    env = _jinja_env(TEMPLATES_DIR)

    console.heading(f"Flavors · {theme_name}")

    with console.progress("Render templates", total=len(OUTPUTS)) as progress:
        for name, output in OUTPUTS.items():
            progress.describe(output)
            _render(env, Template(name=name, output=output, variables=mapping))
            progress.advance()

    _write_theme_names(theme_name, palette)


def _render(env: Environment, template: Template) -> None:
    template_path = TEMPLATES_DIR / template.name

    if not template_path.exists():
        console.warning(f"Template not found: {template_path}")
        return

    try:
        rendered = env.get_template(template.name).render(**template.variables)
    except TemplateError as exc:
        raise ThemeError(f"failed rendering {template.name}: {exc}") from exc

    _write_output(ROOT_DIR / template.output, rendered)


def _write_theme_names(theme_name: str, palette: dict[str, object]) -> None:
    current = _read_theme_names()
    apps = current.get("apps", {})

    apps = cast(dict[str, object], apps) if isinstance(apps, dict) else {}

    names = palette.get("theme_names", {})

    if isinstance(names, dict):
        for app, value in cast(dict[str, object], names).items():
            name = str(value).strip()
            if name:
                apps[str(app).strip()] = name

    content = _theme_names_toml(theme_name, apps)
    _write_output(THEME_NAMES_FILE, content)
    console.success("Updated flavors/theme-names.toml")


def _write_output(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)

    if path.is_symlink():
        path.unlink()

    path.write_text(content, encoding="utf-8")


def _read_theme_names() -> dict[str, object]:
    if not THEME_NAMES_FILE.exists():
        return {}

    try:
        with THEME_NAMES_FILE.open("rb") as theme_file:
            return cast(dict[str, object], tomllib.load(theme_file))
    except tomllib.TOMLDecodeError:
        return {}


def _theme_names_toml(theme_name: str, apps: dict[str, object]) -> str:
    lines = [
        f"flavor = {_toml_string(theme_name)}",
        "",
        "[apps]",
    ]

    for app in sorted(apps):
        value = str(apps[app]).strip()
        if value:
            lines.append(f"{_toml_string(app)} = {_toml_string(value)}")

    lines.append("")
    return "\n".join(lines)


def _toml_string(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def _jinja_env(base_dir: Path) -> Environment:
    return Environment(
        loader=FileSystemLoader(str(base_dir)),
        undefined=cast(type[Undefined], StrictUndefined),
        autoescape=False,
        keep_trailing_newline=True,
        trim_blocks=False,
        lstrip_blocks=False,
    )
