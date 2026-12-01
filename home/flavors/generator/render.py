from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
from tomllib import TOMLDecodeError

try:
    from jinja2 import (
        Environment,
        FileSystemLoader,
        StrictUndefined,
        TemplateError,
        Undefined,
    )
except ModuleNotFoundError as exc:  # pragma: no cover - import-time dependency guard
    raise RuntimeError(
        "Jinja2 not found. Install it with: sudo apt install python3-jinja2"
    ) from exc

from .config import OUTPUTS, PALETTES_DIR, ROOT_DIR, TEMPLATES_DIR, THEME_NAMES_FILE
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
    render = Render(env=_jinja_env(TEMPLATES_DIR), mapping=build_mapping(palette))

    print(f"Generating theme: {theme_name}")

    outputs = {
        path: _render_template(render, template) for template, path in OUTPUTS.items()
    }
    for path, content in outputs.items():
        write_output(ROOT_DIR / path, content)
        print(f"  -> Created {path}")

    write_theme_names(theme_name, palette)


def _render_template(render: Render, template_name: str) -> str:
    try:
        return render.env.get_template(template_name).render(**render.mapping)
    except TemplateError as exc:
        raise ThemeError(f"failed rendering {template_name}: {exc}") from exc


def write_theme_names(theme_name: str, palette: dict[str, object]) -> None:
    current = _read_theme_names()
    apps = toml_table(current.get("apps")) or {}
    names = toml_table(palette.get("theme_names"))

    if names is not None:
        for app, value in names.items():
            name = str(value).strip()
            if name:
                apps[str(app).strip()] = name

    content = _theme_names_toml(theme_name, apps)
    write_output(THEME_NAMES_FILE, content)
    print("  -> Created flavors/theme-names.toml")


def write_output(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)

    if path.is_symlink():
        path.unlink()

    path.write_text(content, encoding="utf-8")


def _read_theme_names() -> dict[str, object]:
    if not THEME_NAMES_FILE.exists():
        return {}

    try:
        return load_toml(THEME_NAMES_FILE)
    except TOMLDecodeError:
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
    undefined: type[Undefined] = StrictUndefined
    return Environment(
        loader=FileSystemLoader(base_dir),
        undefined=undefined,
        autoescape=False,
        keep_trailing_newline=True,
        trim_blocks=False,
        lstrip_blocks=False,
    )
