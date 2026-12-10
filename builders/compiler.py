import hashlib
import os
import shutil
import tempfile
from dataclasses import dataclass
from pathlib import Path

from builders.command import Options, query, run
from builders.errors import BuildError
from builders.source import digest

__all__ = ["Compiler", "bootstrap_compiler", "compiler_probe", "select_compiler"]

PROBE = Path(__file__).with_name("compiler_probe.cpp")


@dataclass(frozen=True)
class Compiler:
    cc: Path
    cxx: Path
    version: str
    target: str
    libstdcxx: Path
    libgcc: Path
    fingerprint: str

    def environment(self) -> dict[str, str]:
        return {**os.environ, "CC": str(self.cc), "CXX": str(self.cxx)}


def bootstrap_compiler() -> Compiler:
    return _inspect(Path("/usr/bin/gcc"), Path("/usr/bin/g++"))


def select_compiler() -> Compiler:
    cc = shutil.which("gcc", path="/usr/local/bin:/usr/bin")
    cxx = shutil.which("g++", path="/usr/local/bin:/usr/bin")
    if cc is None or cxx is None:
        raise BuildError("GNU compiler missing")
    compiler = _inspect(Path(cc), Path(cxx))
    return compiler


def compiler_probe(compiler: Compiler, flags: tuple[str, ...]) -> None:
    with tempfile.TemporaryDirectory(prefix="osyx-compiler-") as temporary:
        directory = Path(temporary)
        (directory / "embed.txt").write_text("ok\n")
        shutil.copyfile(PROBE, directory / "probe.cpp")
        options = Options(cwd=directory)
        run([compiler.cxx, "-std=gnu++26", *flags, "probe.cpp", "-o", "probe"], options)
        run([directory / "probe"], options)


def _inspect(cc: Path, cxx: Path) -> Compiler:
    cc = cc.resolve(strict=True)
    cxx = cxx.resolve(strict=True)
    version = _required([str(cc), "-dumpfullversion", "-dumpversion"])
    target = _required([str(cc), "-dumpmachine"])
    if version != _required([str(cxx), "-dumpfullversion", "-dumpversion"]):
        raise BuildError("GCC and G++ versions differ")
    if target != _required([str(cxx), "-dumpmachine"]):
        raise BuildError("GCC and G++ targets differ")
    _assert_gnu(cc, "c")
    _assert_gnu(cxx, "c++")
    libstdcxx = _runtime(cxx, "libstdc++.so.6")
    libgcc = _runtime(cc, "libgcc_s.so.1")
    paths = [cc, cxx, libstdcxx, libgcc]
    fingerprint = "\n".join([version, target, *(f"{p}:{digest(p)}" for p in paths)])
    return Compiler(
        cc,
        cxx,
        version,
        target,
        libstdcxx,
        libgcc,
        hashlib.sha256(fingerprint.encode()).hexdigest(),
    )


def _required(argv: list[str]) -> str:
    output = query(argv)
    if not output:
        raise BuildError(f"compiler query failed: {' '.join(argv)}")
    return output


def _assert_gnu(path: Path, language: str) -> None:
    macros = query([path, "-dM", "-E", "-x", language, "-"], Options(stdin="\n"))
    if (
        not macros
        or "#define __GNUC__ " not in macros
        or "#define __clang__ " in macros
    ):
        raise BuildError(f"not a GNU compiler: {path}")


def _runtime(path: Path, name: str) -> Path:
    runtime = Path(_required([str(path), f"-print-file-name={name}"]))
    if not runtime.is_absolute() or not runtime.is_file():
        raise BuildError(f"compiler runtime missing: {name}")
    return runtime.resolve(strict=True)
