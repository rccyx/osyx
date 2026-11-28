from dataclasses import dataclass
from pathlib import Path

from builders.cache import Cache, workspace
from builders.command import CommandError, Options, query
from builders.compiler import Compiler, compiler_probe, select_compiler
from builders.install import PREFIX, PRIVATE_PREFIX
from builders.manifest import HyprManifest, Project, read_hypr

__all__ = ["Context", "context", "packages", "specification"]

MANIFEST = Path(__file__).with_name("manifest.toml")


@dataclass(frozen=True)
class Context:
    manifest: HyprManifest
    cache: Cache
    compiler: Compiler
    environment: dict[str, str]
    host_environment: dict[str, str]
    rpath: tuple[str, ...]

    @property
    def linker_args(self) -> tuple[str, ...]:
        return tuple(f"-Wl,-rpath,{path}" for path in self.rpath)

    @property
    def options(self) -> Options:
        return Options(env=self.environment)

    @property
    def host_options(self) -> Options:
        return Options(env=self.host_environment)


def specification() -> HyprManifest:
    return read_hypr(MANIFEST)


def packages(manifest: HyprManifest) -> set[str]:
    return {
        package
        for project in (*manifest.dependencies, *manifest.components)
        for package in project.apt
    } | {"git", "curl", "ca-certificates", "file", "binutils", "dpkg-dev"}


def context() -> Context:
    compiler = select_compiler()
    rpath = tuple(
        {
            str(path): None
            for path in (
                compiler.libstdcxx.parent,
                compiler.libgcc.parent,
                PRIVATE_PREFIX / "lib",
                PREFIX / "lib",
            )
        }
    )
    architecture = query(["dpkg-architecture", "-qDEB_HOST_MULTIARCH"])
    if not architecture:
        raise CommandError("cannot determine Debian multiarch directory")
    environment = _environment(compiler, architecture)
    host_environment = _host_environment(environment, architecture)
    ctx = Context(
        specification(),
        workspace("hypr"),
        compiler,
        environment,
        host_environment,
        rpath,
    )
    compiler_probe(compiler, ctx.linker_args)
    return ctx


def _environment(compiler: Compiler, architecture: str) -> dict[str, str]:
    env = compiler.environment()
    env.pop("LD_LIBRARY_PATH", None)
    env.pop("LD_PRELOAD", None)
    env.pop("PKG_CONFIG_SYSROOT_DIR", None)
    env["PATH"] = (
        f"{PREFIX / 'bin'}:{PRIVATE_PREFIX / 'bin'}:/usr/bin:/bin:/usr/sbin:/sbin"
    )
    env["PKG_CONFIG_PATH"] = ":".join(
        str(path)
        for root in (PRIVATE_PREFIX, PREFIX)
        for path in (
            root / "lib" / architecture / "pkgconfig",
            root / "lib/pkgconfig",
            root / "share/pkgconfig",
        )
    )
    env["PKG_CONFIG_LIBDIR"] = _system_pkgconfig(architecture)
    env["CMAKE_PREFIX_PATH"] = f"{PRIVATE_PREFIX}:{PREFIX}"
    env["XDG_DATA_DIRS"] = f"{PRIVATE_PREFIX / 'share'}:{PREFIX / 'share'}:/usr/share"
    return env


def _system_pkgconfig(architecture: str) -> str:
    return f"/usr/lib/{architecture}/pkgconfig:/usr/lib/pkgconfig:/usr/share/pkgconfig"


def _host_environment(env: dict[str, str], architecture: str) -> dict[str, str]:
    return {
        **env,
        "PATH": "/usr/bin:/bin:/usr/sbin:/sbin",
        "PKG_CONFIG_PATH": "",
        "PKG_CONFIG_LIBDIR": _system_pkgconfig(architecture),
    }


def probe(ctx: Context, project: Project) -> bool:
    if project.probe.startswith("pc:"):
        return (
            query(["pkg-config", "--exists", project.probe[3:]], ctx.options)
            is not None
        )
    if project.probe.startswith("path:"):
        return Path(project.probe[5:]).exists()
    if project.probe == "lua55":
        return all(
            (PRIVATE_PREFIX / name).is_file()
            for name in (
                "bin/lua5.5",
                "bin/luac5.5",
                "include/lua5.5/lua.h",
                "lib/liblua5.5.a",
            )
        )
    raise ValueError(f"unknown probe: {project.probe}")
