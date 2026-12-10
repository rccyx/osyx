from dataclasses import dataclass
from pathlib import Path

from builders.command import Options, query, run
from builders.errors import BuildError
from builders.host import jobs
from builders.hypr_builder.context import Context
from builders.install import PREFIX, PRIVATE_PREFIX
from builders.manifest import Project

__all__ = ["CMake", "cmake_build"]

LIBRARIES = {
    "libinput": "input",
    "xkbcommon": "xkbcommon",
    "hyprutils": "hyprutils",
    "hyprlang": "hyprlang",
    "hyprgraphics": "hyprgraphics",
    "hyprcursor": "hyprcursor",
    "aquamarine": "aquamarine",
    "hyprwire": "hyprwire",
    "hyprtoolkit": "hyprtoolkit",
}


@dataclass(frozen=True)
class CMake:
    project: Project
    prefix: Path


def cmake_build(ctx: Context, spec: CMake) -> None:
    project = spec.project
    directory = ctx.cache.build / project.name
    opts = Options(env={**ctx.environment, "PKG_CONFIG_ALLOW_SYSTEM_LIBS": "1"})
    args = _configure(ctx, spec)
    run(["cmake", "-U", "__pkg_config_checked_*", "-U", "pkgcfg_lib_*", *args], opts)
    cache = directory / "CMakeCache.txt"
    overrides = _overrides(ctx, cache)
    if overrides:
        run(["cmake", *args, *overrides], opts)
    _verify_resolution(ctx, project)
    run(["cmake", "--build", directory, "--parallel", str(jobs())], opts)
    stage = ctx.cache.prepare(project.name)
    run(
        ["cmake", "--install", directory],
        Options(
            env={
                **ctx.environment,
                "DESTDIR": str(stage),
            }
        ),
    )


def _configure(ctx: Context, spec: CMake) -> list[str]:
    link = " ".join(ctx.linker_args)
    rpath = ";".join(ctx.rpath)
    return [
        "--no-warn-unused-cli",
        "-G",
        "Ninja",
        "-S",
        str(ctx.cache.source / spec.project.name),
        "-B",
        str(ctx.cache.build / spec.project.name),
        "-DCMAKE_BUILD_TYPE=Release",
        f"-DCMAKE_INSTALL_PREFIX={spec.prefix}",
        "-DCMAKE_INSTALL_LIBDIR=lib",
        "-DCMAKE_INSTALL_LIBEXECDIR=libexec",
        f"-DCMAKE_C_COMPILER={ctx.compiler.cc}",
        f"-DCMAKE_CXX_COMPILER={ctx.compiler.cxx}",
        "-DCMAKE_CXX_FLAGS=-Wno-clobbered",
        f"-DCMAKE_EXE_LINKER_FLAGS={link}",
        f"-DCMAKE_SHARED_LINKER_FLAGS={link}",
        f"-DCMAKE_MODULE_LINKER_FLAGS={link}",
        f"-DCMAKE_BUILD_RPATH={rpath}",
        f"-DCMAKE_INSTALL_RPATH={rpath}",
        "-DCMAKE_INSTALL_RPATH_USE_LINK_PATH=OFF",
        f"-DCMAKE_PREFIX_PATH={PRIVATE_PREFIX};{PREFIX}",
        f"-DCMAKE_LIBRARY_PATH={PRIVATE_PREFIX}/lib;{PREFIX}/lib",
        f"-DCMAKE_INCLUDE_PATH={PRIVATE_PREFIX}/include;{PREFIX}/include",
        "-DPKG_CONFIG_USE_CMAKE_PREFIX_PATH=ON",
        "-DBUILD_TESTING=OFF",
        "-DINSTALL_TESTS=OFF",
        *spec.project.flags,
    ]


def _entries(cache: Path) -> dict[str, str]:
    entries: dict[str, str] = {}
    for row in cache.read_text().splitlines():
        key, separator, value = row.partition("=")
        if separator and key.startswith("pkgcfg_lib_"):
            entries[key.partition(":")[0]] = value
    return entries


def _library(ctx: Context, module: str) -> Path:
    directory = query(["pkg-config", "--variable=libdir", module], ctx.options)
    if not directory:
        raise BuildError(f"pkg-config library directory missing: {module}")
    library = LIBRARIES[module]
    location = Path(directory)
    candidates = [
        location / f"lib{library}.so",
        *sorted(location.glob(f"lib{library}.so.*")),
    ]
    for candidate in candidates:
        if candidate.is_file():
            return candidate.resolve(strict=True)
    raise BuildError(f"missing library for {module}: {directory}")


def _overrides(ctx: Context, cache: Path) -> list[str]:
    overrides: list[str] = []
    entries = _entries(cache)
    for module, library in LIBRARIES.items():
        keys = [key for key in entries if key.endswith(f"_{library}")]
        if keys:
            expected = _library(ctx, module)
            overrides.extend(f"-D{key}:FILEPATH={expected}" for key in keys)
    return overrides


def _verify_resolution(ctx: Context, project: Project) -> None:
    entries = _entries(ctx.cache.build / project.name / "CMakeCache.txt")
    for module, library in LIBRARIES.items():
        resolved = [
            value for key, value in entries.items() if key.endswith(f"_{library}")
        ]
        if (
            project.name == "Hyprland"
            and module in ("libinput", "xkbcommon")
            and not resolved
        ):
            raise BuildError(f"Hyprland did not resolve {module}")
        if not resolved:
            continue
        expected = _library(ctx, module)
        for location in resolved:
            if Path(location).resolve(strict=True) != expected:
                raise BuildError(
                    f"{project.name} mixed library resolution for {module}: {location}"
                )
