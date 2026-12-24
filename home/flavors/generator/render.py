from __future__ import annotations

import os
import re
from dataclasses import dataclass
from pathlib import Path
from tempfile import NamedTemporaryFile
from tomllib import TOMLDecodeError
from typing import Optional

from jinja2 import (
    Environment,
    FileSystemLoader,
    StrictUndefined,
    TemplateError,
    Undefined,
)

from .catalog import palettes, wallpaper
from .config import (
    NVIM_FLAVORS,
    OUTPUTS,
    ROOT_DIR,
    TEMPLATES_DIR,
    THEME_NAMES_FILE,
)
from .palette import build_mapping, load_toml, toml_table


class ThemeError(Exception):
    pass


@dataclass(frozen=True, slots=True)
class Render:
    env: Environment
    mapping: dict[str, str]


def generate_theme(theme_name: str, keep: bool = False) -> Optional[Path]:
    """Render a theme. keep leaves outputs that already exist untouched."""
    theme_file = palettes().get(theme_name)
    if theme_file is None:
        raise ThemeError(f"theme not found: {theme_name}")

    palette = load_toml(theme_file)
    mapping = build_mapping(palette)

    background = wallpaper(theme_name)
    if background is not None:
        mapping["wallpaper"] = str(background)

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

    names = _theme_names(theme_name, palette)

    for path, content in outputs.items():
        if not (keep and path.exists()):
            write_output(path, content)

    write_output(THEME_NAMES_FILE, names)
    return background


def _render_template(render: Render, template_name: str) -> str:
    try:
        return render.env.get_template(template_name).render(**render.mapping)
    except TemplateError as exc:
        raise ThemeError(f"failed rendering {template_name}: {exc}") from exc


def _theme_names(theme_name: str, palette: dict[str, object]) -> str:
    current = _read_theme_names()
    apps = toml_table(current.get("apps")) or {}
    names = toml_table(palette.get("theme_names"))

    if names is not None:
        for app, value in names.items():
            name = str(value).strip()
            if name and app != "nvim":
                apps[str(app).strip()] = name

    apps.pop("nvim", None)
    scheme = _nvim_colorscheme(theme_name)
    if scheme is not None:
        apps["nvim"] = scheme

    return _theme_names_toml(theme_name, apps)


def _nvim_colorscheme(theme_name: str) -> Optional[str]:
    try:
        settings = load_toml(NVIM_FLAVORS)
    except FileNotFoundError:
        return None
    except (TOMLDecodeError, UnicodeError) as error:
        raise ThemeError(f"invalid Neovim flavor mapping: {NVIM_FLAVORS}") from error

    schemes = toml_table(settings.get("colorschemes", {}))
    if schemes is None:
        raise ThemeError(f"{NVIM_FLAVORS}: colorschemes must be a table")

    value = schemes.get(theme_name)
    if value is None:
        return None

    if not isinstance(value, str) or re.fullmatch(r"[\w\.-]+", value) is None:
        raise ThemeError(f"{NVIM_FLAVORS}: invalid colorscheme for {theme_name}")

    return value


def write_output(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)

    with NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=path.parent, delete_on_close=False
    ) as staged:
        staged.write(content)
        staged.flush()
        os.replace(staged.name, path)


def _read_theme_names() -> dict[str, object]:
    try:
        return load_toml(THEME_NAMES_FILE)
    except FileNotFoundError:
        return {}
    except (TOMLDecodeError, UnicodeError) as error:
        raise ThemeError(f"invalid theme settings: {THEME_NAMES_FILE}") from error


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
    undefined: type[Undefined] = StrictUndefined

    return Environment(
        loader=FileSystemLoader(base_dir),
        undefined=undefined,
        autoescape=False,
        keep_trailing_newline=True,
        trim_blocks=False,
        lstrip_blocks=False,
    )
