import os
import pwd
import shutil
import tomllib
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import Optional, cast

from provisioning.engine import apt
from provisioning.engine.command import probe, root, run
from provisioning.engine.receipt import Receipt, read, save

__all__ = ["install", "uninstall"]


@dataclass(frozen=True, slots=True)
class Declaration:
    packages: tuple[str, ...]
    tools: tuple[str, ...]
    services: tuple[str, ...]
    repos: tuple[Path, ...]
    shell: Optional[str]


CONFIG = (
    Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    / "mise"
    / "conf.d"
)
# a tool's leftovers, like ~/.cargo for Rust, go with the tool. these hold mise
# itself and the blocks' wiring, so they stay until bootstrap removes mise.
MISE = {".config", ".local", ".cache", ".config/mise"}


def install(directory: Path) -> bool:
    """Apply the block's mise.toml when something it declares is missing."""
    probe("mise", "trust", str(directory / "mise.toml"))
    missing = _missing(directory, _declaration(directory))
    exposed = _expose(directory)
    if exposed is not None:
        save(directory.name, {"config": [str(exposed)]})
    if not any(missing.values()):
        return False
    # recorded before applying, so a failed apply can still be reversed.
    save(directory.name, missing)
    before = apt.sources()
    homes = _homes()
    try:
        run("mise", "-C", str(directory), "bootstrap", "--update")
    finally:
        save(directory.name, {"homes": sorted(map(str, _homes() - homes))})
    save(directory.name, {"sources": apt.unowned(apt.sources() - before)})
    return True


def uninstall(directory: Path) -> None:
    receipt = read(directory.name)
    for config in receipt.get("config", []):
        Path(config).unlink(missing_ok=True)
    for tool in receipt.get("tools", []):
        if _has(directory, tool):
            run("mise", "-C", str(directory), "uninstall", tool)
    _remove_homes(receipt)
    _remove_repos(receipt)
    _restore_shell(receipt)
    for service in receipt.get("services", []):
        if _enabled(service):
            root("systemctl", "disable", "--now", service)
    apt.release(receipt.get("packages", []))
    if sources := receipt.get("sources", []):
        root("rm", "-f", "--", *sources)


def _homes() -> set[Path]:
    """What sits directly in ~ and ~/.config, where tools drop their own homes."""
    home = Path.home()
    config = home / ".config"
    found = set(home.iterdir())
    if config.is_dir():
        found |= set(config.iterdir())
    return {path for path in found if path.relative_to(home).as_posix() not in MISE}


def _missing(directory: Path, declared: Declaration) -> Receipt:
    present = apt.installed(declared.packages)
    current = _account().pw_shell
    return {
        "packages": [name for name in declared.packages if name not in present],
        "tools": [tool for tool in declared.tools if not _has(directory, tool)],
        "services": [service for service in declared.services if not _enabled(service)],
        "repos": [str(repo) for repo in declared.repos if not repo.exists()],
        "shell": [current] if declared.shell not in (None, current) else [],
    }


def _remove_homes(receipt: Receipt) -> None:
    for home in map(Path, receipt.get("homes", [])):
        if home.is_dir() and not home.is_symlink():
            shutil.rmtree(home)
        else:
            home.unlink(missing_ok=True)


def _remove_repos(receipt: Receipt) -> None:
    # reverse order removes a plugin checkout before the repository holding it.
    for repo in sorted(receipt.get("repos", []), reverse=True):
        if Path(repo).exists():
            shutil.rmtree(repo)


def _restore_shell(receipt: Receipt) -> None:
    previous = receipt.get("shell", [])
    account = _account()
    if not previous or account.pw_shell == previous[0]:
        return
    root("usermod", "--shell", previous[0], account.pw_name)


def _expose(directory: Path) -> Optional[Path]:
    """Copy the block's tools into the global config so they work everywhere."""
    lines = (directory / "mise.toml").read_text().splitlines()
    end = next(
        (index for index, line in enumerate(lines) if line.startswith("[bootstrap")),
        len(lines),
    )
    if "[tools]" not in lines[:end]:
        return None
    text = "\n".join(lines[:end]).rstrip() + "\n"
    target = CONFIG / f"osyx-{directory.name}.toml"
    if not target.is_file() or target.read_text() != text:
        CONFIG.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    return target


def _enabled(service: str) -> bool:
    return probe("systemctl", "is-enabled", service).stdout.strip() == "enabled"


def _has(directory: Path, tool: str) -> bool:
    return probe("mise", "-C", str(directory), "where", tool).returncode == 0


def _account() -> pwd.struct_passwd:
    return pwd.getpwuid(os.getuid())


def _declaration(directory: Path) -> Declaration:
    text = (directory / "mise.toml").read_text()
    document = cast(dict[str, object], tomllib.loads(text))
    bootstrap = _table(document.get("bootstrap"))
    return Declaration(
        packages=tuple(
            name.removeprefix("apt:")
            for name in _table(bootstrap.get("packages"))
            if name.startswith("apt:")
        ),
        tools=tuple(_tools(_table(document.get("tools")))),
        services=tuple(_table(bootstrap.get("services"))),
        repos=tuple(Path(repo).expanduser() for repo in _table(bootstrap.get("repos"))),
        shell=_text(_table(bootstrap.get("user")).get("login_shell")),
    )


def _tools(table: dict[str, object]) -> Iterator[str]:
    for name, spec in table.items():
        version = spec if isinstance(spec, str) else _table(spec).get("version")
        if not isinstance(version, str):
            raise ValueError(f"tool {name} declares no version")
        yield f"{name}@{version}"


def _text(value: object) -> Optional[str]:
    return value if isinstance(value, str) else None


def _table(value: object) -> dict[str, object]:
    if not isinstance(value, dict):
        return {}
    return cast(dict[str, object], value)
