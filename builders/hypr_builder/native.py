import shutil
from dataclasses import dataclass
from pathlib import Path

from builders.command import Options, run
from builders.errors import BuildError
from builders.host import jobs
from builders.hypr_builder.cmake import CMake, cmake_build
from builders.hypr_builder.context import Context
from builders.install import PREFIX, SESSION
from builders.manifest import Project
from builders.source import Archive, Repository, archive_source, git_source

__all__ = ["Build", "build"]


@dataclass(frozen=True)
class Build:
    project: Project
    prefix: Path
    key: str


def build(ctx: Context, spec: Build) -> None:
    project = spec.project
    directory = ctx.cache.build / project.name
    marker = directory / ".configure-key"
    source = ctx.cache.source / project.name
    if project.driver == "lua-release":
        archive_source(Archive(project.url, project.sha256, "sha256"), source)
    else:
        git_source(Repository(project.url, project.ref), source)
    if directory.exists() and (
        not marker.is_file() or marker.read_text().strip() != spec.key
    ):
        shutil.rmtree(directory)
    directory.mkdir(parents=True, exist_ok=True)
    if project.driver == "cmake":
        cmake_build(ctx, CMake(project, spec.prefix))
    elif project.driver == "meson":
        _meson(ctx, spec)
    elif project.driver == "lua-release":
        _lua(ctx, spec)
    else:
        raise BuildError(f"unknown driver: {project.driver}")
    if project.name == "Hyprland":
        _session(ctx.cache.stage(project.name))
    marker.write_text(spec.key + "\n")
    ctx.cache.complete(project.name, spec.key)


def _meson(ctx: Context, spec: Build) -> None:
    project = spec.project
    source = ctx.cache.source / project.name
    directory = ctx.cache.build / project.name
    env = {**ctx.environment, "LDFLAGS": " ".join(ctx.linker_args)}
    flags = (
        ["--reconfigure"]
        if (directory / "meson-private/coredata.dat").is_file()
        else []
    )
    run(
        [
            "meson",
            "setup",
            *flags,
            directory,
            source,
            f"--prefix={spec.prefix}",
            "--libdir=lib",
            "--buildtype=release",
            *project.flags,
        ],
        Options(env=env),
    )
    run(["meson", "compile", "-C", directory, "-j", str(jobs())], Options(env=env))
    stage = ctx.cache.prepare(project.name)
    run(
        ["meson", "install", "-C", directory, "--no-rebuild"],
        Options(
            env={
                **env,
                "DESTDIR": str(stage),
            }
        ),
    )


def _lua(ctx: Context, spec: Build) -> None:
    source = ctx.cache.source / spec.project.name
    marker = ctx.cache.build / spec.project.name / ".configure-key"
    if not marker.is_file() or marker.read_text().strip() != spec.key:
        run(["make", "-C", source, "clean"], ctx.options)
    run(
        [
            "make",
            "-C",
            source,
            f"-j{jobs()}",
            "all",
            f"CC={ctx.compiler.cc}",
            "MYCFLAGS=-fPIC -DLUA_USE_LINUX",
            f"MYLDFLAGS={' '.join(ctx.linker_args)}",
            "MYLIBS=-ldl",
        ],
        ctx.options,
    )
    stage = ctx.cache.prepare(spec.project.name)
    root = stage / spec.prefix.relative_to("/")
    _lua_artifacts(source / "src", root)
    _lua_pkgconfig(root, spec.prefix)


def _lua_artifacts(source: Path, root: Path) -> None:
    artifacts = {
        "lua": "bin/lua5.5",
        "luac": "bin/luac5.5",
        "liblua.a": "lib/liblua5.5.a",
        "lua.h": "include/lua5.5/lua.h",
        "luaconf.h": "include/lua5.5/luaconf.h",
        "lauxlib.h": "include/lua5.5/lauxlib.h",
        "lualib.h": "include/lua5.5/lualib.h",
    }
    for name, relative in artifacts.items():
        destination = root / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / name, destination)
        destination.chmod(0o755 if relative.startswith("bin/") else 0o644)
    (root / "include/lua5.5/lua.hpp").write_text(
        '#ifndef LUA_HPP\n#define LUA_HPP\nextern "C" {\n'
        '#include "lua.h"\n#include "lauxlib.h"\n#include "lualib.h"\n}\n#endif\n'
    )


def _lua_pkgconfig(root: Path, prefix: Path) -> None:
    directory = root / "lib/pkgconfig"
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "lua5.5.pc").write_text(
        f"prefix={prefix}\n"
        "exec_prefix=${prefix}\n"
        "libdir=${exec_prefix}/lib\n"
        "includedir=${prefix}/include/lua5.5\n"
        "Name: Lua\nDescription: Lua 5.5 language engine\nVersion: 5.5.0\n"
        "Libs: -L${libdir} -llua5.5 -lm -ldl\n"
        "Cflags: -I${includedir}\n"
    )


def _session(stage: Path) -> None:
    source = stage / PREFIX.relative_to("/") / "share/wayland-sessions/hyprland.desktop"
    if not source.is_file():
        raise BuildError("Hyprland session file missing from stage")
    destination = stage / SESSION.relative_to("/")
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, destination)
