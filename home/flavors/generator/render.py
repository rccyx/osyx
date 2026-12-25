from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import Optional

from jinja2 import (
    Environment,
    FileSystemLoader,
    StrictUndefined,
    TemplateError,
    Undefined,
)

from .catalog import flavors, palette, texture, wallpaper
from .config import (
    OUTPUTS,
    ROOT_DIR,
    TEMPLATES_DIR,
    THEME_NAMES_FILE,
)
from .palette import build_mapping, load_toml


class ThemeError(Exception):
    pass


@dataclass(frozen=True, slots=True)
class Render:
    env: Environment
    mapping: dict[str, str]


def generate_theme(theme_name: str, keep: bool = False) -> Optional[Path]:
    """Render a theme. keep leaves outputs that already exist untouched."""
    folder = flavors().get(theme_name)
    if folder is None:
        raise ThemeError(f"theme not found: {theme_name}")

    for path, content in render_theme(theme_name, folder).items():
        if not (keep and path.exists()):
            write_output(path, content)

    write_output(THEME_NAMES_FILE, f"flavor = {_toml_string(theme_name)}\n")
    return wallpaper(folder)


def render_theme(theme_name: str, folder: Path) -> dict[Path, str]:
    mapping = build_mapping(load_toml(palette(folder)))
    mapping["flavor"] = theme_name

    background = wallpaper(folder)
    if background is not None:
        mapping["wallpaper"] = str(background)

    mapping["plate_texture"] = str(texture(folder))

    render = Render(env=_jinja_env(TEMPLATES_DIR), mapping=mapping)

    outputs = {
        ROOT_DIR / path: _render_template(render, template)
        for template, path in OUTPUTS.items()
    }

    git_theme = ROOT_DIR / ".config/osyx/git/theme.j2"
    if git_theme.is_file():
        env = render.env.overlay(loader=FileSystemLoader(git_theme.parent))
        outputs[git_theme.with_suffix("")] = _render_template(
            Render(env=env, mapping=mapping), git_theme.name
        )

    return outputs


def _render_template(render: Render, template_name: str) -> str:
    try:
        return render.env.get_template(template_name).render(**render.mapping)
    except TemplateError as exc:
        raise ThemeError(f"failed rendering {template_name}: {exc}") from exc


def write_output(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)

    with NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=path.parent, delete_on_close=False
    ) as staged:
        staged.write(content)
        staged.flush()
        os.replace(staged.name, path)


def _toml_string(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def _jinja_env(base_dir: Path) -> Environment:
    undefined: type[Undefined] = StrictUndefined

    return Environment(
        loader=FileSystemLoader(base_dir),
        undefined=undefined,
        autoescape=False,
        keep_trailing_newline=True,
        trim_blocks=False,
        lstrip_blocks=False,
    )
