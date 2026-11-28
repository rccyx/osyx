from dataclasses import dataclass, field
from pathlib import Path
from typing import Literal

from core.manifest import Entry, entries, mapping, table
from core.state import ErrorTag, ProvisionError
from desktop.enablers import EnablerSpec, enablers
from host.firmware import intel
from packages.install import Release, releases

__all__ = ["Catalog", "Resource", "catalog"]

_RUNTIME_ORDER = ("go", "node", "pnpm", "uv", "python", "rust")
_RUNTIME_REQUIRES: dict[str, tuple[str, ...]] = {
    "node": ("libatomic1",),
    "pnpm": ("runtime-node",),
    "python": ("runtime-uv",),
    "rust": ("build-essential",),
}
_CARGO_REQUIRES: dict[str, tuple[str, ...]] = {
    "swww": ("apt-wallpaper",),
    "wl-screenrec": ("apt-recorder", "clang", "libclang-dev"),
    "bluetui": ("bluez", "libdbus-1-dev"),
    "impala": ("iwd", "libdbus-1-dev"),
}

Kind = Literal[
    "apt",
    "home",
    "system",
    "network",
    "login-shell",
    "release",
    "cargo",
    "pipx",
    "pnpm",
    "appearance",
    "enabler",
]


@dataclass(frozen=True)
class Resource:
    kind: Kind
    requires: tuple[str, ...] = ()


@dataclass
class Catalog:
    resources: dict[str, Resource] = field(default_factory=dict)
    groups: dict[str, tuple[str, ...]] = field(default_factory=dict)
    apt: dict[str, Entry] = field(default_factory=dict)
    releases: dict[str, Release] = field(default_factory=dict)
    cargo: dict[str, Entry] = field(default_factory=dict)
    pipx: dict[str, Entry] = field(default_factory=dict)
    pnpm: dict[str, Entry] = field(default_factory=dict)
    enablers: dict[str, EnablerSpec] = field(default_factory=dict)
    tools: dict[str, object] = field(default_factory=dict)

    def options(self, manager: str, name: str) -> dict[str, object]:
        return mapping(mapping(self.tools.get(manager, {})).get(name, {}))

    def resolve(self, targets: tuple[str, ...], *, requires: bool) -> tuple[str, ...]:
        ordered: dict[str, None] = {}
        active: set[str] = set()

        def _visit(name: str) -> None:
            if name in active:
                raise ProvisionError(ErrorTag.MANIFEST, f"dependency cycle: {name}")
            if name in ordered:
                return
            active.add(name)
            members = self._group(name, requires=requires)
            if members is None:
                dependencies = self._requirements(name, requires=requires)
            else:
                dependencies = members
            for dependency in dependencies:
                _visit(dependency)
            if members is None:
                ordered[name] = None
            active.remove(name)

        for target in targets:
            _visit(target)
        return tuple(ordered)

    def _group(self, name: str, *, requires: bool) -> tuple[str, ...] | None:
        if name == "firmware-intel":
            return (
                intel()
                if requires
                else ("intel-cpu", "intel-gpu", "intel-wifi", "intel-audio")
            )
        return self.groups.get(name)

    def _requirements(self, name: str, *, requires: bool) -> tuple[str, ...]:
        resource = self.resources.get(name)
        if resource is None:
            raise ProvisionError(ErrorTag.MANIFEST, f"unknown resource: {name}")
        return resource.requires if requires else ()


def catalog(root: Path) -> Catalog:
    inventory = Catalog()
    deps = root / "deps"
    for category in ("apt", "firmware"):
        for path in sorted((deps / category).glob("*.deps")):
            _apt_group(inventory, path)
    inventory.releases = releases(deps / "releases.toml")
    inventory.cargo = entries(deps / "cargo.deps")
    inventory.pipx = entries(deps / "pipx.deps")
    inventory.pnpm = entries(deps / "pnpm.deps")
    inventory.enablers = enablers(root / "enablers/manifest.toml")
    inventory.tools = table(deps / "tools.toml")
    _validate_package_locks(inventory, deps / "locks")
    _add_resources(inventory)
    _add_groups(inventory)
    for name in inventory.groups:
        inventory.resolve((name,), requires=True)
    return inventory


def _validate_package_locks(inventory: Catalog, locks: Path) -> None:
    for backend in (inventory.cargo, inventory.pipx, inventory.pnpm):
        for entry in backend.values():
            if not entry.version:
                raise ProvisionError(
                    ErrorTag.MANIFEST, f"{entry.name} requires an exact version"
                )
    for entry in inventory.pipx.values():
        path = locks / "pipx" / f"{entry.name}.txt"
        if (
            not path.is_file()
            or f"{entry.name}=={entry.version}" not in path.read_text().splitlines()
        ):
            raise ProvisionError(
                ErrorTag.MANIFEST,
                f"missing or outdated pipx constraints for {entry.name}",
            )
    for entry in inventory.pnpm.values():
        path = locks / "pnpm" / entry.name
        if (
            not (path / "pnpm-lock.yaml").is_file()
            or not (path / "package.json").is_file()
        ):
            raise ProvisionError(
                ErrorTag.MANIFEST, f"missing pnpm lock for {entry.name}"
            )


def _add_resources(inventory: Catalog) -> None:
    inventory.resources.update(
        {
            "home": Resource("home"),
            "host-settings": Resource("system", ("apt-system", "apt-bootstrap")),
            "network-services": Resource("network", ("apt-networking",)),
            "login-shell": Resource("login-shell", ("zsh",)),
            "fonts": Resource("appearance", ("fontconfig",)),
            "gtk": Resource("appearance", ("apt-appearance",)),
            "shell": Resource("appearance", ("zsh", "git")),
        }
    )
    for name in _RUNTIME_ORDER:
        inventory.resources[f"runtime-{name}"] = Resource(
            "release", _RUNTIME_REQUIRES.get(name, ())
        )
    inventory.resources["gh"] = Resource("release")
    inventory.resources["yazi"] = Resource("release", ("file",))
    for name in inventory.cargo:
        required = (
            "runtimes",
            "build-essential",
            "pkgconf",
            *_CARGO_REQUIRES.get(name, ()),
        )
        inventory.resources[name] = Resource("cargo", required)
    for name in inventory.pipx:
        inventory.resources[name] = Resource("pipx", ("pipx",))
    for name in inventory.pnpm:
        inventory.resources[name] = Resource("pnpm", ("runtimes",))
    for name, spec in inventory.enablers.items():
        inventory.resources[name] = Resource("enabler", spec.requires)


def _add_groups(inventory: Catalog) -> None:
    inventory.groups.update(
        {
            "system": ("apt-bootstrap", "apt-system", "host-settings"),
            "networking": ("apt-networking", "network-services"),
            "audio": ("apt-audio",),
            "desktop": ("apt-desktop",),
            "terminal": ("apt-terminal", "login-shell", "shell"),
            "appearance": ("apt-appearance", "fonts", "gtk"),
            "development": ("apt-development", "gh"),
            "login": ("apt-login",),
            "runtimes": tuple(f"runtime-{name}" for name in _RUNTIME_ORDER),
            "cargo-tools": ("apt-recorder", "apt-wallpaper", *inventory.cargo),
            "pipx-tools": tuple(inventory.pipx),
            "pnpm-tools": tuple(inventory.pnpm),
            "enablers": ("apt-enablers", *inventory.enablers),
            "workstation": (
                "home",
                "system",
                "networking",
                "audio",
                "desktop",
                "terminal",
                "appearance",
                "development",
                "login",
                "runtimes",
                "pipx-tools",
                "pnpm-tools",
                "cargo-tools",
                "enablers",
            ),
        }
    )


def _apt_group(inventory: Catalog, path: Path) -> None:
    packages = entries(path)
    for name, entry in packages.items():
        if name in inventory.resources:
            raise ProvisionError(ErrorTag.MANIFEST, f"duplicate package: {name}")
        inventory.apt[name] = entry
        inventory.resources[name] = Resource("apt")
    name = path.stem if path.parent.name == "firmware" else f"apt-{path.stem}"
    inventory.groups[name] = tuple(packages)
