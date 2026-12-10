import os
import subprocess
import sys
from dataclasses import replace
from pathlib import Path
from pwd import struct_passwd
from typing import cast

from tui import console

from core import HostError, ManifestError, OwnershipConflict, Receipt
from engine.catalog import Catalog, catalog
from engine.request import HOST_STATE, ROOT, Request
from engine.worker import Worker, receipt_path, root_resource
from host import account, intel
from packages import Apt

__all__ = ["WorkerFailure", "execute"]


class WorkerFailure(Exception):
    """A worker process exited unsuccessfully."""

    def __init__(self, resource: str, cause: subprocess.CalledProcessError) -> None:
        super().__init__(f"worker for {resource} failed")
        self.status = cause.returncode


def execute(request: Request) -> None:
    user = account(request.user)
    inventory = catalog(ROOT)
    if request.worker:
        if (
            request.target not in inventory.resources
            or os.getuid() != user.pw_uid
            or root_resource(inventory, request.target)
        ):
            raise HostError("invalid user worker")
        Worker(inventory, user).execute(request, request.target)
        return
    _validate(request, inventory)
    if os.geteuid() != 0:
        # one root coordinator, with all user-owned work delegated back to the account
        command = ["sudo", "--", str(ROOT / "main"), *sys.argv[1:]]
        if not request.user:
            command.extend(["--user", user.pw_name])
        os.execvp("sudo", command)
    console.heading(f"OSYX · {request.action} {request.target}")
    _Coordinator(inventory, user).run(request)


class _Coordinator:
    def __init__(self, catalog: Catalog, user: struct_passwd) -> None:
        self._catalog = catalog
        self._user = user

    def run(self, request: Request) -> None:
        if request.action not in ("apply", "destroy"):
            self._execute(request)
            return
        if not request.yes and not cast(bool, sys.stdin.isatty()):
            raise HostError("noninteractive apply/destroy requires --yes")
        lock = Receipt(HOST_STATE / "orchestrator.json")
        with lock.locked():
            previous = lock.values.get("settings", {}).get("user")
            if previous and previous != self._user.pw_name:
                raise HostError(f"host is managed for {previous}")
            lock.values["settings"] = {"user": self._user.pw_name}
            lock.save()
            self._execute(request)

    def _execute(self, request: Request) -> None:
        targets = self._select(request)
        removing = request.action == "destroy" or request.destroying
        names = self._catalog.resolve(targets, requires=not removing)
        if removing:
            self._check_removal(names)
            names = tuple(reversed(names))
        if not names:
            console.info("no resources selected")
            return
        if request.action == "destroy" and not request.yes:
            if not console.confirm(
                f"Destroy owned resources for {request.target}?", default=True
            ):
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
        return self._catalog.resources[name].kind == "apt"

    def _select(self, request: Request) -> tuple[str, ...]:
        selected: tuple[str, ...] = (request.target,)
        if request.action == "apply" and not request.yes:
            if request.target == "workstation":
                selected = self._select_workstation(request)
            elif not console.confirm(f"Apply {request.target}?", default=True):
                return ()
        if request.firmware_intel:
            return (*selected, "firmware-intel")
        return selected

    def _select_workstation(self, request: Request) -> tuple[str, ...]:
        chosen = ["home", "system"]
        for group in self._catalog.groups["workstation"]:
            if group in chosen:
                continue
            if group == "enablers":
                chosen.extend(
                    name
                    for name in self._catalog.enablers
                    if console.confirm(f"Apply enabler {name}?", default=True)
                )
            elif console.confirm(f"Apply {group}?", default=True):
                chosen.append(group)
        if (
            not request.firmware_intel
            and intel()
            and console.confirm("Apply detected Intel firmware?")
        ):
            chosen.append("firmware-intel")
        return tuple(chosen)

    def _apt(self, request: Request, names: list[str]) -> None:
        if not names:
            return
        receipt = Receipt(HOST_STATE / "apt.json")
        apt = Apt(receipt, self._catalog.apt)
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
        console.section(name)
        if root_resource(self._catalog, name):
            Worker(self._catalog, self._user).execute(request, name)
            return
        home = self._user.pw_dir
        command = [
            "runuser",
            "-u",
            self._user.pw_name,
            "--",
            "env",
            "-i",
            f"HOME={home}",
            f"USER={self._user.pw_name}",
            f"LOGNAME={self._user.pw_name}",
            f"PATH={home}/.local/bin:/usr/local/bin:/usr/bin:/bin",
            f"XDG_RUNTIME_DIR=/run/user/{self._user.pw_uid}",
            str(ROOT / "main"),
            request.action,
            name,
            "--worker",
            "--user",
            self._user.pw_name,
        ]
        if request.replace_home:
            command.append("--replace-home")
        if request.destroying:
            command.append("--destroy")
        try:
            subprocess.run(command, check=True)
        except subprocess.CalledProcessError as error:
            raise WorkerFailure(name, error) from error

    def _check_removal(self, names: tuple[str, ...]) -> None:
        removing = set(names)
        for name, resource in self._catalog.resources.items():
            if name in removing or resource.kind == "apt":
                continue
            dependencies = set(self._catalog.resolve(resource.requires, requires=True))
            if not removing.intersection(dependencies):
                continue
            if receipt_path(self._catalog, self._user)(name).is_file():
                raise OwnershipConflict(f"destroy {name} before its dependencies")


def _validate(request: Request, inventory: Catalog) -> None:
    if request.target.startswith("runtime-") or request.target.startswith("intel-"):
        raise ManifestError("use runtimes or firmware-intel as a group")
    if (
        request.target not in inventory.resources
        and request.target not in inventory.groups
        and request.target != "firmware-intel"
    ):
        raise ManifestError(f"unknown resource: {request.target}")
    if not Path("/etc/debian_version").exists() or os.uname().machine != "x86_64":
        raise HostError("OSYX currently targets Debian amd64")
    if "VERSION_CODENAME=trixie" not in Path("/etc/os-release").read_text():
        raise HostError("OSYX currently targets Debian 13 (Trixie)")
