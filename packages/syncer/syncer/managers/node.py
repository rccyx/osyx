from __future__ import annotations

from dataclasses import dataclass

from syncer.execution import Command, has, require_command, run
from syncer.json_types import array_items, decode, object_fields
from syncer.lockfile import VersionPin
from syncer.terminal import note

__all__ = [
    "NodePackages",
    "capture_npm_global",
    "capture_pnpm_global",
    "restore_npm_pnpm",
]


def capture_npm_global() -> dict[str, VersionPin]:
    return _capture_global("npm")


def capture_pnpm_global() -> dict[str, VersionPin]:
    return _capture_global("pnpm")


def restore_npm_pnpm(packages: NodePackages, dry: bool) -> None:
    if not packages.pins:
        return
    require_command(packages.manager)
    specs = [
        f"{name}@{pin['version']}" if pin["version"] != "unknown" else name
        for name, pin in packages.pins.items()
    ]
    action = "install" if packages.manager == "npm" else "add"
    note(f"{packages.manager} {action} -g {len(specs)} pkgs")
    if not dry:
        run(Command((packages.manager, action, "-g", *specs)))


def _capture_global(manager: str) -> dict[str, VersionPin]:
    if not has(manager):
        return {}
    output = run(Command((manager, "ls", "-g", "--depth=0", "--json")))
    try:
        snapshot = decode(output)
        if manager == "pnpm":
            snapshot = array_items(snapshot)[0]
        dependencies = object_fields(object_fields(snapshot).get("dependencies", {}))
        return {
            name: VersionPin(version=str(object_fields(pin).get("version", "unknown")))
            for name, pin in dependencies.items()
            if isinstance(pin, dict)
        }
    except (ValueError, IndexError) as exc:
        raise ValueError(f"Cannot capture {manager}_global: {exc}") from exc


@dataclass(frozen=True)
class NodePackages:
    manager: str
    pins: dict[str, VersionPin]
