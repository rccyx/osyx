from __future__ import annotations

import shutil
from pathlib import Path
from typing import Optional

from tui import console

from syncer.execution import Command, has, require_command, run
from syncer.json_types import decode, object_fields, text
from syncer.lockfile import PipxInjected, PipxPin
from syncer.managers.install import InstallPlan, install, install_with_fallback

__all__ = ["capture_pip3", "capture_pipx", "capture_uv", "restore_pipx", "restore_uv"]


def capture_pipx() -> dict[str, PipxPin]:
    if not has("pipx"):
        return {}
    r = run(Command(("pipx", "list", "--json")))
    try:
        snapshot = decode(r)
        venvs = object_fields(object_fields(snapshot).get("venvs") or {})
        return {name: _pipx_pin(venv) for name, venv in venvs.items()}
    except ValueError as exc:
        raise ValueError(f"Cannot capture pipx: {exc}") from exc


def capture_uv() -> list[str]:
    if not has("uv"):
        return []
    r = run(Command(("uv", "tool", "list")))
    return [line.split()[0] for line in r.splitlines() if line.strip()]


def capture_pip3() -> list[str]:
    pip3 = _find_system_pip3()
    if not pip3:
        return []
    r = run(Command((pip3, "freeze")))
    return [line for line in r.splitlines() if line and (not line.startswith("#"))]


def restore_pipx(pins: dict[str, PipxPin], dry: bool) -> None:
    if not pins:
        return
    require_command("pipx")
    for name, pin in pins.items():
        spec = f"{name}=={pin['version']}" if pin["version"] != "unknown" else name
        console.info(f"pipx install {spec}")
        if dry:
            continue
        install_with_fallback(
            Command(("pipx", "install", spec)), Command(("pipx", "install", name))
        )
        _inject_pipx_packages(name, pin["injected"])


def restore_uv(tools: list[str], dry: bool) -> None:
    install(InstallPlan(("uv", "tool", "install"), {tool: tool for tool in tools}), dry)


def _pipx_pin(venv: object) -> PipxPin:
    metadata = object_fields(object_fields(venv).get("metadata") or {})
    main = object_fields(metadata.get("main_package") or {})
    injected = object_fields(metadata.get("injected_packages") or {})
    return PipxPin(
        version=_pipx_version(main),
        python_version=text(metadata.get("python_version") or "unknown"),
        injected=[_pipx_injection(name, pin) for name, pin in injected.items()],
    )


def _pipx_injection(name: str, pin: object) -> PipxInjected:
    fields = object_fields(pin)
    return PipxInjected(
        package=text(fields.get("package") or name), version=_pipx_version(fields)
    )


def _pipx_version(fields: dict[str, object]) -> str:
    return text(fields.get("package_version") or fields.get("version") or "unknown")


def _find_system_pip3() -> Optional[str]:
    """Return the path to a non-conda pip3, or None."""
    for candidate in ("/usr/bin/pip3", "/usr/local/bin/pip3"):
        if Path(candidate).exists():
            return candidate
    found = shutil.which("pip3")
    if found and "miniconda" not in found and ("conda" not in found):
        return found
    return None


def _inject_pipx_packages(name: str, injected: list[PipxInjected]) -> None:
    for pin in injected:
        spec = (
            f"{pin['package']}=={pin['version']}"
            if pin["version"] != "unknown"
            else pin["package"]
        )
        run(Command(("pipx", "inject", name, spec)))
