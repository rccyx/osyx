import os
import subprocess
import sys
from dataclasses import replace
from pathlib import Path
from pwd import struct_passwd
from typing import assert_never, cast

from core.state import ErrorTag, ProvisionError, Receipt
from engine.catalog import Catalog, catalog
from engine.request import HOST_STATE, ROOT, Request, parse
from engine.worker import Worker, receipt_path, root_resource
from host.account import account
from host.firmware import intel
from packages.apt import Apt


def main() -> int:
    try:
        return _run(parse())
    except ProvisionError as exc:
        return _report(exc)
    except (OSError, ValueError) as exc:
        print(f"osyx [host]: {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("osyx: interrupted, rerun to resume or destroy", file=sys.stderr)
        return 130


def _run(request: Request) -> int:
    user = account(request.user)
    inventory = catalog(ROOT)
    if request.worker:
        if (
            request.target not in inventory.resources
            or os.getuid() != user.pw_uid
            or root_resource(inventory, request.target)
        ):
            raise ProvisionError(ErrorTag.HOST, "invalid user worker")
        Worker(inventory, user).execute(request, request.target)
        return 0
    _validate(request, inventory)
    if os.geteuid() != 0:
        # one root coordinator, with all user-owned work delegated back to the account
        command = ["sudo", "--", str(ROOT / "main"), *sys.argv[1:]]
        if not request.user:
            command.extend(["--user", user.pw_name])
        return subprocess.run(command, check=False).returncode
    Coordinator(inventory, user).run(request)
    return 0


def _report(exc: ProvisionError) -> int:
    match exc.tag:
        case ErrorTag.MANIFEST | ErrorTag.CONFLICT | ErrorTag.HOST | ErrorTag.STATE:
            code = 2
        case ErrorTag.COMMAND | ErrorTag.ARTIFACT | ErrorTag.VERIFY:
            code = 1
        case _:
            assert_never(exc.tag)
    print(f"osyx [{exc.tag}]: {exc}", file=sys.stderr)
    if exc.__cause__:
        print(f"caused by: {exc.__cause__}", file=sys.stderr)
    return code


class Coordinator:
    def __init__(self, catalog: Catalog, user: struct_passwd):
        self.catalog = catalog
        self.user = user

    def run(self, request: Request) -> None:
        if request.action not in ("apply", "destroy"):
            self._execute(request)
            return
        if not request.yes and not cast(bool, sys.stdin.isatty()):
            raise ProvisionError(
                ErrorTag.HOST, "noninteractive apply/destroy requires --yes"
            )
        lock = Receipt(HOST_STATE / "orchestrator.json")
        with lock.locked():
            previous = lock.values.get("settings", {}).get("user")
            if previous and previous != self.user.pw_name:
                raise ProvisionError(ErrorTag.HOST, f"host is managed for {previous}")
            lock.values["settings"] = {"user": self.user.pw_name}
            lock.save()
            self._execute(request)

    def _execute(self, request: Request) -> None:
        targets = self._select(request)
        removing = request.action == "destroy" or request.destroying
        names = self.catalog.resolve(targets, requires=not removing)
        if removing:
            self._check_removal(names)
            names = tuple(reversed(names))
        if not names:
            print("no resources selected")
            return
        if request.action == "destroy" and not request.yes:
            if not _confirm(f"Destroy owned resources for {request.target}?"):
                return
        if removing:
            self._remove(request, names)
        else:
            self._provision(request, names)

    def _remove(self, request: Request, names: tuple[str, ...]) -> None:
        apt_names = [name for name in names if self._is_apt(name)]
        if request.action == "destroy":
            self._apt(replace(request, action="plan", destroying=True), apt_names)
        for name in names:
            if not self._is_apt(name):
                self._resource(request, name)
        self._apt(request, apt_names)

    def _provision(self, request: Request, names: tuple[str, ...]) -> None:
        # home precedes package installation and apt prerequisites precede consumers.
        if "home" in names:
            self._resource(request, "home")
        self._apt(request, [name for name in names if self._is_apt(name)])
        for name in names:
            if name != "home" and not self._is_apt(name):
                self._resource(request, name)

    def _is_apt(self, name: str) -> bool:
        return self.catalog.resources[name].kind == "apt"

    def _select(self, request: Request) -> tuple[str, ...]:
        selected: tuple[str, ...] = (request.target,)
        if request.action == "apply" and not request.yes:
            if request.target == "workstation":
                selected = self._select_workstation(request)
            elif not _confirm(f"Apply {request.target}?"):
                return ()
        if request.firmware_intel:
            return (*selected, "firmware-intel")
        return selected

    def _select_workstation(self, request: Request) -> tuple[str, ...]:
        chosen = ["home", "system"]
        for group in self.catalog.groups["workstation"]:
            if group in chosen:
                continue
            if group == "enablers":
                chosen.extend(
                    name
                    for name in self.catalog.enablers
                    if _confirm(f"Apply enabler {name}?")
                )
            elif _confirm(f"Apply {group}?"):
                chosen.append(group)
        if not request.firmware_intel and _confirm_firmware():
            chosen.append("firmware-intel")
        return tuple(chosen)

    def _apt(self, request: Request, names: list[str]) -> None:
        if not names:
            return
        receipt = Receipt(HOST_STATE / "apt.json")
        apt = Apt(receipt, self.catalog.apt)
        if request.action in ("plan", "doctor"):
            receipt.load()
            if request.destroying:
                apt.plan_remove(names)
            elif request.action == "plan":
                apt.plan(names)
            else:
                apt.doctor(names)
        else:
            with receipt.locked():
                if request.action == "apply":
                    apt.apply(names)
                else:
                    apt.reset(names)

    def _resource(self, request: Request, name: str) -> None:
        print(f"[{name}]", flush=True)
        if root_resource(self.catalog, name):
            Worker(self.catalog, self.user).execute(request, name)
            return
        home = self.user.pw_dir
        command = [
            "runuser",
            "-u",
            self.user.pw_name,
            "--",
            "env",
            "-i",
            f"HOME={home}",
            f"USER={self.user.pw_name}",
            f"LOGNAME={self.user.pw_name}",
            f"PATH={home}/.local/bin:/usr/local/bin:/usr/bin:/bin",
            f"XDG_RUNTIME_DIR=/run/user/{self.user.pw_uid}",
            str(ROOT / "main"),
            request.action,
            name,
            "--worker",
            "--user",
            self.user.pw_name,
        ]
        if request.replace_home:
            command.append("--replace-home")
        if request.destroying:
            command.append("--destroy")
        completed = subprocess.run(command, check=False)
        if completed.returncode:
            raise SystemExit(completed.returncode)

    def _check_removal(self, names: tuple[str, ...]) -> None:
        removing = set(names)
        for name, resource in self.catalog.resources.items():
            if name in removing or resource.kind == "apt":
                continue
            dependencies = set(self.catalog.resolve(resource.requires, requires=True))
            if not removing.intersection(dependencies):
                continue
            if receipt_path(self.catalog, self.user)(name).is_file():
                raise ProvisionError(
                    ErrorTag.CONFLICT, f"destroy {name} before its dependencies"
                )


def _validate(request: Request, inventory: Catalog) -> None:
    if request.target.startswith("runtime-") or request.target.startswith("intel-"):
        raise ProvisionError(
            ErrorTag.MANIFEST, "use runtimes or firmware-intel as a group"
        )
    if (
        request.target not in inventory.resources
        and request.target not in inventory.groups
        and request.target != "firmware-intel"
    ):
        raise ProvisionError(ErrorTag.MANIFEST, f"unknown resource: {request.target}")
    if not Path("/etc/debian_version").exists() or os.uname().machine != "x86_64":
        raise ProvisionError(ErrorTag.HOST, "OSYX currently targets Debian amd64")
    if "VERSION_CODENAME=trixie" not in Path("/etc/os-release").read_text():
        raise ProvisionError(ErrorTag.HOST, "OSYX currently targets Debian 13 (Trixie)")


def _confirm_firmware() -> bool:
    try:
        supported = bool(intel())
    except ProvisionError:
        return False
    return supported and input(
        "Apply detected Intel firmware? [y/N] "
    ).strip().lower() in (
        "y",
        "yes",
    )


def _confirm(prompt: str) -> bool:
    return input(f"{prompt} [Y/n] ").strip().lower() in ("", "y", "yes")


if __name__ == "__main__":
    raise SystemExit(main())
