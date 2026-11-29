import re
from dataclasses import dataclass, replace
from pathlib import Path

from tui import console

from builders.command import CommandError, query, run
from builders.hypr_builder.context import Context, probe
from builders.hypr_builder.deps import validate_dependencies
from builders.install import PREFIX, PRIVATE_PREFIX, SESSION, verify
from builders.receipt import read_receipt, receipt_path

__all__ = ["validate_stack"]

LIBRARIES = {
    "hyprutils": "libhyprutils.so",
    "hyprlang": "libhyprlang.so",
    "hyprgraphics": "libhyprgraphics.so",
    "hyprwire": "libhyprwire.so",
    "hyprcursor": "libhyprcursor.so",
    "hyprtoolkit": "libhyprtoolkit.so",
    "aquamarine": "libaquamarine.so",
    "dep-libinput": "libinput.so",
    "dep-libxkbcommon": "libxkbcommon.so",
}


@dataclass(frozen=True)
class Link:
    binary: Path
    name: str
    path: Path
    required_by_managed: bool = True


def validate_stack(ctx: Context) -> None:
    validate_dependencies(ctx)
    for project in ctx.manifest.components:
        verify("hypr", project.name)
        if not probe(ctx, project):
            raise CommandError(f"component probe failed: {project.name}")
    _libraries(ctx)
    _elf(ctx)
    _session()
    run([PREFIX / "bin/Hyprland", "--version"], ctx.options)
    console.success("Hyprland stack")


def _libraries(ctx: Context) -> None:
    loader = query(["ldconfig", "-p"], ctx.options)
    if loader is None:
        raise CommandError("cannot inspect dynamic linker cache")
    for name, family in LIBRARIES.items():
        private = name.startswith("dep-")
        receipt = read_receipt(receipt_path("hypr", name))
        if receipt is None:
            if private:
                continue
            raise CommandError(f"missing library receipt: {name}")
        root = (PRIVATE_PREFIX if private else PREFIX) / "lib"
        owned = {Path(path) for path in receipt.files}
        _library_family(root / family, owned)
        libraries = (
            path
            for path in owned
            if path.parent == root
            and path.name.startswith(family)
            and not path.is_symlink()
        )
        for path in libraries:
            _verify_soname(path, loader)


def _verify_soname(path: Path, loader: str) -> None:
    root = path.parent
    soname = _soname(path)
    if soname is None or not (root / soname).exists():
        raise CommandError(f"invalid SONAME: {path}")
    visible = any(
        location.is_relative_to(root) for location in _loader_paths(loader, soname)
    )
    private = root == PRIVATE_PREFIX / "lib"
    if private and visible:
        raise CommandError(f"private library exposed globally: {soname}")
    if not private and not visible:
        raise CommandError(f"library absent from linker cache: {soname}")


def _library_family(library: Path, owned: set[Path]) -> None:
    root, family = library.parent, library.name
    found = False
    for path in root.glob(f"{family}*"):
        if path not in owned:
            raise CommandError(f"unmanaged ABI file: {path}")
        if path.is_symlink() and not path.exists():
            raise CommandError(f"broken library symlink: {path}")
        if path.is_file() and not path.is_symlink():
            found = True
    if not found:
        raise CommandError(f"shared library missing: {root / family}")


def _soname(path: Path) -> str | None:
    dynamic = query(["readelf", "-d", path]) or ""
    match = re.search(r"\(SONAME\).*\[([^]]+)\]", dynamic)
    return match[1] if match else None


def _loader_paths(output: str, soname: str) -> list[Path]:
    paths: list[Path] = []
    for line in output.splitlines():
        fields = line.split()
        if fields and fields[0] == soname and "=>" in fields:
            paths.append(Path(fields[-1]))
    return paths


def _elf(ctx: Context) -> None:
    for project in ctx.manifest.components:
        receipt = read_receipt(receipt_path("hypr", project.name))
        if receipt is None:
            raise CommandError(f"missing receipt: {project.name}")
        for name in receipt.files:
            path = Path(name)
            if path.is_symlink() or not path.is_file():
                continue
            with path.open("rb") as stream:
                magic = stream.read(4)
            if magic == b"\x7fELF":
                _elf_file(ctx, path)


def _needed(ctx: Context, path: Path) -> set[str]:
    dynamic = query(["readelf", "-d", path], ctx.options)
    if dynamic is None:
        raise CommandError(f"cannot inspect ELF: {path}")
    return {match[1] for match in re.finditer(r"\(NEEDED\).*\[([^]]+)\]", dynamic)}


def _elf_file(ctx: Context, path: Path) -> None:
    needed = _needed(ctx, path)
    if not needed:
        return
    for name in needed:
        if re.fullmatch(r"lib(?:hypr[^.]*|aquamarine)\.so", name):
            raise CommandError(f"unversioned managed library: {path} -> {name}")
    links = _links(ctx, path)
    required = needed | _managed_needs(ctx, links)
    for link in links:
        _resolution(ctx, replace(link, required_by_managed=link.name in required))


def _links(ctx: Context, path: Path) -> list[Link]:
    output = query(["ldd", path], ctx.options)
    if output is None or "not found" in output:
        raise CommandError(f"unresolved runtime dependency: {path}\n{output or ''}")
    links: list[Link] = []
    for line in output.splitlines():
        fields = line.split()
        if len(fields) >= 3 and fields[1] == "=>":
            links.append(Link(path, fields[0], Path(fields[2])))
    return links


def _managed_needs(ctx: Context, links: list[Link]) -> set[str]:
    # ldd includes system-owned transitive dependencies. only managed consumers
    # must use the private fallbacks.
    needed: set[str] = set()
    for link in links:
        if not any(link.name.startswith(family) for family in LIBRARIES.values()):
            continue
        resolved = link.path.resolve(strict=True)
        if resolved.is_relative_to(PREFIX / "lib"):
            needed.update(_needed(ctx, resolved))
    return needed


def _resolution(ctx: Context, link: Link) -> None:
    resolved = link.path.resolve(strict=True)
    if link.name == "libstdc++.so.6" and resolved != ctx.compiler.libstdcxx:
        raise CommandError(f"wrong C++ runtime: {link.binary} -> {resolved}")
    if link.name == "libgcc_s.so.1" and resolved != ctx.compiler.libgcc:
        raise CommandError(f"wrong GCC runtime: {link.binary} -> {resolved}")
    for owner, family in LIBRARIES.items():
        if not link.name.startswith(family):
            continue
        private = owner.startswith("dep-")
        if private and (
            not link.required_by_managed or not receipt_path("hypr", owner).is_file()
        ):
            continue
        prefix = PRIVATE_PREFIX if private else PREFIX
        if not resolved.is_relative_to(prefix / "lib"):
            raise CommandError(f"wrong library resolution: {link.binary} -> {resolved}")


def _session() -> None:
    if not (PREFIX / "bin/start-hyprland").is_file() or not SESSION.is_file():
        raise CommandError("Hyprland session missing")
    entries = [
        line.partition("=")[2]
        for line in SESSION.read_text().splitlines()
        if line.startswith("Exec=")
    ]
    if not any("start-hyprland" in entry for entry in entries):
        raise CommandError("Hyprland session does not launch start-hyprland")
