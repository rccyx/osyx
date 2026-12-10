import re
import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from builders.errors import BuildError

__all__ = ["GccManifest", "HyprManifest", "Project", "read_gcc", "read_hypr"]


@dataclass(frozen=True)
class GccManifest:
    version: str
    url: str
    sha512: str
    flags: tuple[str, ...]
    apt: tuple[str, ...]


@dataclass(frozen=True)
class Project:
    name: str
    url: str
    ref: str
    driver: str
    probe: str
    flags: tuple[str, ...]
    apt: tuple[str, ...]
    module: str = ""
    minimum: str = ""
    sha256: str = ""


@dataclass(frozen=True)
class HyprManifest:
    dependencies: tuple[Project, ...]
    components: tuple[Project, ...]


def read_gcc(path: Path) -> GccManifest:
    table = _read(path)
    checksum = _string(table, "sha512")
    if not re.fullmatch("[a-f0-9]{128}", checksum):
        raise BuildError("invalid GCC SHA-512")
    return GccManifest(
        version=_string(table, "version"),
        url=_url(table),
        sha512=checksum,
        flags=_strings(table, "flags"),
        apt=_strings(table, "apt"),
    )


def read_hypr(path: Path) -> HyprManifest:
    table = _read(path)
    dependencies = tuple(_project(row) for row in _tables(table, "dependencies"))
    components = tuple(_project(row) for row in _tables(table, "components"))
    names = [project.name for project in (*dependencies, *components)]
    if len(names) != len(set(names)):
        raise BuildError("duplicate Hyprland project")
    if any(not p.module or not p.minimum for p in dependencies):
        raise BuildError("fallback dependency needs a module and minimum version")
    return HyprManifest(dependencies, components)


def _read(path: Path) -> dict[str, object]:
    with path.open("rb") as stream:
        try:
            return cast(dict[str, object], tomllib.load(stream))
        except (UnicodeError, tomllib.TOMLDecodeError) as error:
            raise BuildError(f"invalid build manifest: {path}") from error


def _string(table: dict[str, object], name: str) -> str:
    value = table.get(name)
    if not isinstance(value, str) or not value:
        raise BuildError(f"missing manifest string: {name}")
    return value


def _strings(table: dict[str, object], name: str) -> tuple[str, ...]:
    value = table.get(name)
    if not isinstance(value, list):
        raise BuildError(f"invalid manifest list: {name}")
    entries = cast(list[object], value)
    if not all(isinstance(entry, str) for entry in entries):
        raise BuildError(f"non-string manifest entry: {name}")
    return tuple(cast(list[str], entries))


def _tables(table: dict[str, object], name: str) -> list[dict[str, object]]:
    value = table.get(name)
    if not isinstance(value, list):
        raise BuildError(f"invalid manifest table: {name}")
    entries = cast(list[object], value)
    if not all(isinstance(entry, dict) for entry in entries):
        raise BuildError(f"invalid manifest entry: {name}")
    return cast(list[dict[str, object]], entries)


def _url(table: dict[str, object]) -> str:
    url = _string(table, "url")
    if not url.startswith("https://"):
        raise BuildError(f"expected HTTPS source: {url}")
    return url


def _project(table: dict[str, object]) -> Project:
    name = _string(table, "name")
    driver = _string(table, "driver")
    checksum = table.get("sha256", "")
    if not re.fullmatch("[a-zA-Z0-9_.-]+", name) or name in (".", ".."):
        raise BuildError(f"invalid project name: {name}")
    if driver not in ("cmake", "meson", "lua-release"):
        raise BuildError(f"unknown build driver: {driver}")
    if not isinstance(checksum, str):
        raise BuildError("invalid SHA-256")
    if driver == "lua-release" and not re.fullmatch("[a-f0-9]{64}", checksum):
        raise BuildError(f"invalid archive checksum: {name}")
    return Project(
        name=name,
        url=_url(table),
        ref=_string(table, "ref"),
        driver=driver,
        probe=_string(table, "probe"),
        flags=_strings(table, "flags"),
        apt=_strings(table, "apt"),
        module=_string(table, "module") if "module" in table else "",
        minimum=_string(table, "minimum") if "minimum" in table else "",
        sha256=checksum,
    )
