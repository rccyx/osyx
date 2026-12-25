import os
import pwd
import shutil
import tomllib
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import Optional, cast

from provisioning.engine.command import probe, root, run
from provisioning.engine.receipt import Receipt, read, save

__all__ = ["install", "uninstall"]


@dataclass(frozen=True, slots=True)
class Declaration:
    tools: tuple[str, ...]
    repos: tuple[Path, ...]
    shell: Optional[str]


CONFIG = (
    Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    / "mise"
    / "conf.d"
)
# the folders our tools make in a home. uninstall never touches any other,
# because someone else can make one while an install runs
HOMES = tuple(
    Path.home() / name for name in (".cargo", ".rustup", ".npm", ".bun", ".config/go")
)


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
    absent = [home for home in HOMES if not home.exists()]
    try:
        run("mise", "-C", str(directory), "bootstrap", "--update")
    finally:
        save(directory.name, {"homes": [str(home) for home in absent if home.exists()]})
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


def _missing(directory: Path, declared: Declaration) -> Receipt:
    current = _account().pw_shell
    return {
        "tools": [tool for tool in declared.tools if not _has(directory, tool)],
        "repos": [str(repo) for repo in declared.repos if not repo.exists()],
        "shell": [current] if declared.shell not in (None, current) else [],
    }


def _remove_homes(receipt: Receipt) -> None:
    made = receipt.get("homes", [])
    for home in HOMES:
        if str(home) in made and home.is_dir() and not home.is_symlink():
            shutil.rmtree(home)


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


def _has(directory: Path, tool: str) -> bool:
    return probe("mise", "-C", str(directory), "where", tool).returncode == 0


def _account() -> pwd.struct_passwd:
    return pwd.getpwuid(os.getuid())


def _declaration(directory: Path) -> Declaration:
    text = (directory / "mise.toml").read_text()
    document = cast(dict[str, object], tomllib.loads(text))
    bootstrap = _table(document.get("bootstrap"))
    return Declaration(
        tools=tuple(_tools(_table(document.get("tools")))),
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
