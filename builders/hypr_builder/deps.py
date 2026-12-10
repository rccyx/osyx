from dataclasses import dataclass
from pathlib import Path

from tui import console

from builders.cache import fingerprint
from builders.command import Options, matches, query
from builders.errors import BuildError
from builders.host import package_versions
from builders.hypr_builder.context import Context, probe
from builders.hypr_builder.native import Build, build
from builders.install import PRIVATE_PREFIX, Stage, install, installed, remove, verify
from builders.manifest import Project
from builders.receipt import STATE, read_receipt, receipt_path

__all__ = [
    "apply_dependencies",
    "dependency_fingerprint",
    "plan_dependencies",
    "validate_dependencies",
]

LIBINPUT_SYMBOLS = (
    "libinput_tablet_tool_config_eraser_button_set_mode",
    "libinput_tablet_tool_config_eraser_button_get_default_button",
    "libinput_tablet_tool_config_eraser_button_set_button",
)


@dataclass(frozen=True)
class Resolution:
    version: str
    libdir: str
    bindir: str
    prefix: str


def plan_dependencies(ctx: Context) -> None:
    for project in ctx.manifest.dependencies:
        if _host_usable(ctx, project):
            console.info(f"[host] {project.name}")
        else:
            key = _key(ctx, project)
            stage = Stage(
                "hypr", f"dep-{project.name}", ctx.cache.stage(project.name), key
            )
            action = (
                "installed"
                if installed(stage)
                else ("restore" if ctx.cache.current(project.name, key) else "build")
            )
            console.info(f"[{action}] {project.name}")


def apply_dependencies(ctx: Context) -> None:
    for project in ctx.manifest.dependencies:
        name = f"dep-{project.name}"
        if _host_usable(ctx, project):
            if receipt_path("hypr", name).is_file():
                remove("hypr", name)
            console.info(f"[host] {project.name}")
            continue
        key = _key(ctx, project)
        stage = Stage("hypr", name, ctx.cache.stage(project.name), key)
        if not installed(stage):
            if not ctx.cache.current(project.name, key):
                build(ctx, Build(project, PRIVATE_PREFIX, key))
            install(stage)
        _assert_private(ctx, project)


def validate_dependencies(ctx: Context) -> None:
    for project in ctx.manifest.dependencies:
        name = f"dep-{project.name}"
        if receipt_path("hypr", name).is_file():
            verify("hypr", name)
            _assert_private(ctx, project)
        elif not _host_usable(ctx, project):
            raise BuildError(f"missing dependency: {project.name}")
        else:
            active = _resolve(ctx.options, project.module)
            if not _usable(ctx.options, project):
                raise BuildError(f"active dependency invalid: {project.name}")
            if Path(active.prefix).is_relative_to("/usr/local"):
                raise BuildError(f"unmanaged dependency shadows host: {project.name}")


def dependency_fingerprint(ctx: Context) -> str:
    resolutions = {
        project.name: repr(_resolve(ctx.options, project.module))
        for project in ctx.manifest.dependencies
    }
    receipts = {
        path.stem: receipt.key
        for path in (STATE / "hypr").glob("dep-*.json")
        if (receipt := read_receipt(path)) is not None
    }
    return repr(sorted((resolutions | receipts).items()))


def _key(ctx: Context, project: Project) -> str:
    return fingerprint(
        {
            "project": repr(project),
            "prefix": str(PRIVATE_PREFIX),
            "compiler": ctx.compiler.fingerprint,
            "apt": repr(sorted(package_versions(project.apt).items())),
        }
    )


def _resolve(options: Options, module: str) -> Resolution:
    if not matches(["pkg-config", "--exists", module], options):
        return Resolution("", "", "", "")
    version = query(["pkg-config", "--modversion", module], options)
    return Resolution(
        version,
        query(["pkg-config", "--variable=libdir", module], options),
        query(["pkg-config", "--variable=bindir", module], options),
        query(["pkg-config", "--variable=prefix", module], options),
    )


def _host_usable(ctx: Context, project: Project) -> bool:
    resolution = _resolve(ctx.host_options, project.module)
    if not resolution.prefix or Path(resolution.prefix).is_relative_to("/usr/local"):
        return False
    return _usable(ctx.host_options, project)


def _usable(options: Options, project: Project) -> bool:
    resolution = _resolve(options, project.module)
    if not resolution.version:
        return False
    if not matches(
        ["dpkg", "--compare-versions", resolution.version, "ge", project.minimum]
    ):
        return False
    if project.name == "libinput":
        return _libinput(resolution.libdir)
    if project.name == "lua55":
        include = query(
            ["pkg-config", "--variable=includedir", project.module], options
        )
        return bool(
            include
            and (Path(include) / "lua.h").is_file()
            and (Path(resolution.libdir) / "liblua5.5.a").is_file()
        )
    if project.name == "wayland-scanner":
        return (Path(resolution.bindir) / "wayland-scanner").is_file()
    return True


def _libinput(directory: str) -> bool:
    if not directory:
        return False
    path = Path(directory) / "libinput.so"
    if not path.is_file():
        return False
    symbols = query(["readelf", "--wide", "--syms", path])
    exported = {
        line.split()[-1].split("@", 1)[0]
        for line in symbols.splitlines()
        if line.split()
    }
    return all(symbol in exported for symbol in LIBINPUT_SYMBOLS)


def _assert_private(ctx: Context, project: Project) -> None:
    resolution = _resolve(ctx.options, project.module)
    if not resolution.prefix or not Path(resolution.prefix).is_relative_to(
        PRIVATE_PREFIX
    ):
        raise BuildError(
            f"dependency does not resolve through private prefix: {project.name}"
        )
    if not _usable(ctx.options, project):
        raise BuildError(f"private dependency failed validation: {project.name}")
    if project.name == "lua55" and not probe(ctx, project):
        raise BuildError("private Lua executables missing")
