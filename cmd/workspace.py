#!/usr/bin/env python3
"""Reads the workspace members and their system packages from Cargo.

`workspace.py matrix` prints the GitHub Actions matrix, one entry per member.
`workspace.py tools` prints every member that has a program to install.
`workspace.py apt` prints every Debian package the whole workspace needs.
`workspace.py apt <member>` prints only what that member and the members it
depends on link or run, leaving out the base toolchain.
"""

import json
import subprocess
import sys
from dataclasses import dataclass

__all__ = ["main"]


@dataclass(frozen=True, slots=True)
class Member:
    name: str
    apt: tuple[str, ...]
    members: tuple[str, ...]
    bin: bool


@dataclass(frozen=True, slots=True)
class Workspace:
    apt: tuple[str, ...]
    members: dict[str, Member]


USAGE = "usage: workspace.py matrix | workspace.py tools | workspace.py apt [member]"


def main() -> None:
    args = sys.argv[1:]
    workspace = _load()

    if args == ["matrix"]:
        print(json.dumps(_matrix(workspace)))
    elif args == ["tools"]:
        print("\n".join(_tools(workspace)))
    elif args == ["apt"]:
        print("\n".join(_everything(workspace)))
    elif len(args) == 2 and args[0] == "apt":
        print("\n".join(_closure(workspace, args[1])))
    else:
        raise SystemExit(USAGE)


def _load() -> Workspace:
    output = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"],
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    metadata = _object(json.loads(output), "cargo metadata")
    packages = _list(metadata.get("packages"), "packages")
    parsed = [_object(package, "package") for package in packages]
    names = {_string(package.get("name"), "name") for package in parsed}
    members = [_member(package, names) for package in parsed]

    return Workspace(
        apt=_apt(metadata.get("metadata")),
        members={member.name: member for member in members},
    )


def _member(package: dict[str, object], names: set[str]) -> Member:
    dependencies = _list(package.get("dependencies"), "dependencies")
    linked: set[str] = set()
    for value in dependencies:
        dependency = _object(value, "dependency")
        if "path" in dependency:
            linked.add(_string(dependency.get("name"), "dependency name"))

    targets = _list(package.get("targets"), "targets")
    kinds = [
        _list(_object(target, "target").get("kind"), "kind")
        for target in targets
    ]

    return Member(
        name=_string(package.get("name"), "name"),
        apt=_apt(package.get("metadata")),
        members=tuple(sorted(linked & names)),
        bin=any("bin" in kind for kind in kinds),
    )


def _matrix(workspace: Workspace) -> dict[str, list[dict[str, object]]]:
    entries: list[dict[str, object]] = [
        {"package": member.name, "bin": member.bin}
        for member in sorted(workspace.members.values(), key=lambda m: m.name)
    ]
    return {"include": entries}


def _tools(workspace: Workspace) -> list[str]:
    return sorted(m.name for m in workspace.members.values() if m.bin)


def _everything(workspace: Workspace) -> list[str]:
    packages = set(workspace.apt)
    for member in workspace.members.values():
        packages.update(member.apt)
    return sorted(packages)


# a member needs the system packages of every workspace member it builds
# against, so record pulls in libpulse through audio without listing it twice
def _closure(workspace: Workspace, name: str) -> list[str]:
    if name not in workspace.members:
        raise SystemExit(f"unknown workspace member: {name}")

    seen: set[str] = set()
    pending = [name]
    packages: set[str] = set()
    while pending:
        member = workspace.members[pending.pop()]
        if member.name in seen:
            continue
        seen.add(member.name)
        packages.update(member.apt)
        pending.extend(member.members)

    return sorted(packages)


def _apt(metadata: object) -> tuple[str, ...]:
    if metadata is None:
        return ()
    system = _object(metadata, "metadata").get("system")
    if system is None:
        return ()
    apt = _list(_object(system, "metadata.system").get("apt"), "apt")
    return tuple(_string(name, "apt package") for name in apt)


def _object(value: object, label: str) -> dict[str, object]:
    if not isinstance(value, dict):
        raise ValueError(f"{label} isn't a JSON object")
    return value


def _list(value: object, label: str) -> list[object]:
    if not isinstance(value, list):
        raise ValueError(f"{label} isn't a JSON array")
    return value


def _string(value: object, label: str) -> str:
    if not isinstance(value, str):
        raise ValueError(f"{label} isn't a string")
    return value


if __name__ == "__main__":
    main()
