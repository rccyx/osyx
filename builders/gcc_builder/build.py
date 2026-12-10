import shutil
from pathlib import Path

from tui import console

from builders.cache import Cache, fingerprint, workspace
from builders.command import Options, run
from builders.compiler import bootstrap_compiler, compiler_probe, select_compiler
from builders.errors import BuildError
from builders.host import install_packages, jobs, missing_packages, package_versions
from builders.install import (
    GCC_PREFIX,
    PREFIX,
    Stage,
    destroy,
    install,
    installed,
    verify,
)
from builders.manifest import GccManifest, read_gcc
from builders.source import Archive, archive_source, digest

__all__ = ["apply", "doctor", "plan", "remove"]

MANIFEST = Path(__file__).with_name("manifest.toml")
NAME = "gcc"


def plan() -> None:
    spec = read_gcc(MANIFEST)
    missing = missing_packages(spec.apt)
    if missing:
        console.info(f"[apt] {' '.join(missing)}")
        console.info(f"[build] GCC {spec.version} (toolchain inspection after APT)")
        return
    cache = workspace(NAME)
    key = _key(spec)
    stage = Stage(NAME, NAME, cache.stage(NAME), key)
    if installed(stage):
        console.info(f"[installed] GCC {spec.version}")
    elif cache.current(NAME, key):
        console.info(f"[restore] GCC {spec.version}")
    else:
        console.info(f"[build] GCC {spec.version}")


def apply() -> None:
    spec = read_gcc(MANIFEST)
    install_packages(spec.apt)
    cache = workspace(NAME)
    key = _key(spec)
    stage = Stage(NAME, NAME, cache.stage(NAME), key)
    if not installed(stage):
        if not cache.current(NAME, key):
            _build(spec, cache)
            cache.complete(NAME, key)
        install(stage)
    doctor()


def doctor() -> None:
    spec = read_gcc(MANIFEST)
    verify(NAME, NAME)
    compiler = select_compiler()
    if (
        compiler.version != spec.version
        or not compiler.cc.is_relative_to(GCC_PREFIX)
        or not compiler.cxx.is_relative_to(GCC_PREFIX)
    ):
        raise BuildError("installed compiler does not match the GCC manifest")
    compiler_probe(compiler, ())
    if not installed(Stage(NAME, NAME, workspace(NAME).stage(NAME), _key(spec))):
        raise BuildError("GCC differs from current build inputs")
    console.success(f"GCC {compiler.version} {compiler.target}")


def remove() -> None:
    destroy(NAME)
    workspace(NAME).clear()


def _key(spec: GccManifest) -> str:
    compiler = bootstrap_compiler()
    packages = package_versions(spec.apt)
    return fingerprint(
        {
            "target": NAME,
            "manifest": digest(MANIFEST),
            "compiler": compiler.fingerprint,
            "packages": repr(sorted(packages.items())),
        }
    )


def _build(spec: GccManifest, cache: Cache) -> None:
    source = cache.source / NAME
    archive_source(Archive(spec.url, spec.sha512, "sha512"), source)
    compiler = bootstrap_compiler()
    directory = cache.build / NAME
    directory.mkdir(parents=True, exist_ok=True)
    config = directory / ".configure-key"
    key = _key(spec)
    if not config.is_file() or config.read_text().strip() != key:
        shutil.rmtree(directory)
        directory.mkdir()
        run(
            [
                source / "configure",
                f"--prefix={GCC_PREFIX}",
                f"--libdir={GCC_PREFIX / 'lib'}",
                f"--libexecdir={GCC_PREFIX / 'libexec'}",
                *spec.flags,
            ],
            Options(cwd=directory, env=compiler.environment()),
        )
        config.write_text(key + "\n")
    run(["make", "-C", directory, f"-j{jobs()}"])
    stage = cache.prepare(NAME)
    run(["make", "-C", directory, f"DESTDIR={stage}", "install-strip"])
    _finish_stage(stage)


def _finish_stage(stage: Path) -> None:
    prefix = stage / GCC_PREFIX.relative_to("/")
    (prefix / "share/info/dir").unlink(missing_ok=True)
    for binary in ("gcc", "g++"):
        if not (prefix / "bin" / binary).is_file():
            raise BuildError(f"compiler was not staged: {binary}")
        link = stage / PREFIX.relative_to("/") / "bin" / binary
        link.parent.mkdir(parents=True, exist_ok=True)
        link.symlink_to(GCC_PREFIX / "bin" / binary)
    conf = stage / "etc/ld.so.conf.d/gccyx.conf"
    conf.parent.mkdir(parents=True, exist_ok=True)
    conf.write_text(f"{GCC_PREFIX / 'lib'}\n")
