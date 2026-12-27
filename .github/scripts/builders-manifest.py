#!/usr/bin/env python3
"""Reads the builder manifests for CI.

`builders-manifest.py versions` prints `key=value` lines for $GITHUB_OUTPUT, so job
names carry the pinned versions without repeating them in YAML. Hyprland is pinned
by commit, so its version is the VERSION file Hyprland ships at that commit.
`builders-manifest.py summary` prints a Markdown table of everything the builders
compile, for $GITHUB_STEP_SUMMARY.
"""

import sys
import tomllib
import urllib.request
from dataclasses import dataclass
from http.client import HTTPResponse
from pathlib import Path
from typing import cast

__all__ = ["main"]


@dataclass(frozen=True, slots=True)
class Source:
    name: str
    url: str
    ref: str


@dataclass(frozen=True, slots=True)
class Gcc:
    version: str
    url: str
    flags: tuple[str, ...]


ROOT = Path(__file__).resolve().parents[2] / "builders"

GCC = ROOT / "gcc_builder" / "manifest.toml"

HYPR = ROOT / "hypr_builder" / "manifest.toml"

HYPRLAND = "Hyprland"

GITHUB = "https://github.com/"

RAW = "https://raw.githubusercontent.com/"

USAGE = "usage: builders-manifest versions | builders-manifest summary"


def main() -> None:
    match sys.argv[1:]:
        case ["versions"]:
            print(f"gcc={_gcc().version}")
            print(f"hyprland={_hyprland_version()}")
        case ["summary"]:
            print("\n".join(_summary()))
        case _:
            raise SystemExit(USAGE)


def _summary() -> list[str]:
    gcc = _gcc()
    lines = [
        f"### gcc {gcc.version}",
        "",
        f"Source: {gcc.url}",
        "",
        "| configure flag |",
        "| --- |",
        *(f"| `{flag}` |" for flag in gcc.flags),
        "",
        "### hypr stack",
        "",
        "| kind | name | ref |",
        "| --- | --- | --- |",
    ]
    manifest = _load(HYPR)
    for kind, label in (("dependencies", "dependency"), ("components", "component")):
        lines.extend(
            f"| {label} | [{source.name}]({source.url}) | `{source.ref}` |"
            for source in _sources(manifest, kind)
        )
    return lines


def _hyprland_version() -> str:
    sources = _sources(_load(HYPR), "components")
    hyprland = next(source for source in sources if source.name == HYPRLAND)
    if not hyprland.url.startswith(GITHUB):
        raise ValueError(f"{HYPRLAND} isn't hosted on GitHub: {hyprland.url}")
    repository = hyprland.url.removeprefix(GITHUB).removesuffix(".git")
    url = f"{RAW}{repository}/{hyprland.ref}/VERSION"
    response = cast(HTTPResponse, urllib.request.urlopen(url, timeout=30))
    with response:
        return response.read().decode().strip()


def _gcc() -> Gcc:
    manifest = _load(GCC)
    flags = _list(manifest.get("flags"), "flags")
    return Gcc(
        version=_string(manifest.get("version"), "version"),
        url=_string(manifest.get("url"), "url"),
        flags=tuple(_string(flag, "flag") for flag in flags),
    )


def _sources(manifest: dict[str, object], kind: str) -> list[Source]:
    entries = _list(manifest.get(kind), kind)
    sources: list[Source] = []
    for value in entries:
        entry = _table(value, kind)
        sources.append(
            Source(
                name=_string(entry.get("name"), "name"),
                url=_string(entry.get("url"), "url"),
                ref=_string(entry.get("ref"), "ref"),
            )
        )
    return sources


def _load(path: Path) -> dict[str, object]:
    with path.open("rb") as file:
        return cast(dict[str, object], tomllib.load(file))


def _table(value: object, label: str) -> dict[str, object]:
    if not isinstance(value, dict):
        raise ValueError(f"{label} entry isn't a table")
    return value


def _list(value: object, label: str) -> list[object]:
    if not isinstance(value, list):
        raise ValueError(f"{label} isn't an array")
    return value


def _string(value: object, label: str) -> str:
    if not isinstance(value, str):
        raise ValueError(f"{label} isn't a string")
    return value


if __name__ == "__main__":
    main()
