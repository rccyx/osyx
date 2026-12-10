from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path
from tempfile import NamedTemporaryFile
from tomllib import TOMLDecodeError

from jinja2 import (
    Environment,
    FileSystemLoader,
    StrictUndefined,
    TemplateError,
    Undefined,
)

from .config import (
    BACKGROUNDS_DIR,
    OUTPUTS,
    PALETTES_DIR,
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


def generate_theme(theme_name: str) -> None:
    theme_file = PALETTES_DIR / f"{theme_name}.toml"

    if not theme_file.exists():
        raise ThemeError(f"theme file not found: {theme_file}")

    palette = load_toml(theme_file)
    mapping = build_mapping(palette)
    mapping["wallpaper"] = str(_wallpaper(theme_name))
    render = Render(env=_jinja_env(TEMPLATES_DIR), mapping=mapping)

    outputs = {
        path: _render_template(render, template) for template, path in OUTPUTS.items()
    }
    names = _theme_names(theme_name, palette)
    for path, content in outputs.items():
        write_output(ROOT_DIR / path, content)

    write_output(THEME_NAMES_FILE, names)


def _wallpaper(theme_name: str) -> Path:
    for extension in ("jpg", "png", "jpeg", "webp"):
        path = BACKGROUNDS_DIR / f"{theme_name}.{extension}"
        if path.is_file():
            return path.resolve()
    raise ThemeError(f"background not found for {theme_name} in {BACKGROUNDS_DIR}")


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
            if name:
                apps[str(app).strip()] = name

    return _theme_names_toml(theme_name, apps)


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
