from __future__ import annotations

from pathlib import Path
from tomllib import load
from typing import Optional

from .colors import color_variants


def load_toml(path: Path) -> dict[str, object]:
    with path.open("rb") as palette_file:
        document: dict[str, object] = load(palette_file)
    return document


def toml_table(value: object) -> Optional[dict[str, object]]:
    if isinstance(value, dict):
        table: dict[str, object] = value
        return table
    return None


def build_mapping(data: dict[str, object]) -> dict[str, str]:
    mapping: dict[str, str] = {}

    for section, value in data.items():
        table = toml_table(value)
        if table is not None:
            mapping.update(_section_mapping(section, table))
        else:
            mapping[section] = str(value)

    return mapping


def _section_mapping(section: str, values: dict[str, object]) -> dict[str, str]:
    mapping: dict[str, str] = {}

    for key, raw_value in values.items():
        raw = str(raw_value).strip().lstrip("#")
        name = f"{section}_{key}"
        mapping[name] = raw

        if raw and raw.lower() != "none":
            mapping.update(_safe_color_variants(name, raw))

    return mapping


def _safe_color_variants(name: str, raw: str) -> dict[str, str]:
    try:
        variants = color_variants(raw)
    except ValueError:
        return {}

    return {f"{name}_{variant}": value for variant, value in variants.items()}
