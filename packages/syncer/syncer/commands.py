from __future__ import annotations

import os
import socket
from datetime import UTC, datetime
from pathlib import Path

from tui import console

from syncer.execution import PROXY_VARS, Command, has, require_command, run
from syncer.lockfile import (
    LOCK_FILENAME,
    SCHEMA_VERSION,
    SyncLock,
    atomic_write_json,
    load_lock,
    os_info,
)
from syncer.managers import (
    NodePackages,
    RestoreOptions,
    capture_apt,
    capture_apt_config,
    capture_cargo,
    capture_flatpak,
    capture_gnome_keys,
    capture_go_tools,
    capture_mise,
    capture_nix,
    capture_npm_global,
    capture_pip3,
    capture_pipx,
    capture_pnpm_global,
    capture_rustup,
    capture_snap,
    capture_uv,
    restore_apt,
    restore_apt_config,
    restore_cargo,
    restore_gnome_keys,
    restore_go,
    restore_mise,
    restore_nix,
    restore_npm_pnpm,
    restore_pipx,
    restore_rustup,
    restore_uv,
)
from syncer.repository import git_sync

__all__ = ["cmd_backup", "cmd_diff", "cmd_restore", "cmd_status"]


def cmd_diff(pkg_dir: Path) -> int:
    lock = load_lock(pkg_dir / LOCK_FILENAME)
    if not lock:
        console.error("No lock file")
        return 1
    console.heading("syncer diff")
    counts = (
        ("mise", len(lock["mise"]), len(capture_mise())),
        ("apt", len(lock["apt"]), len(capture_apt())),
    )
    for name, locked, current in counts:
        difference = current - locked
        if difference:
            console.info(f"  {name}: {locked} -> {current} ({difference:+d})")
    return 0


def cmd_status(pkg_dir: Path) -> int:
    lock = load_lock(pkg_dir / LOCK_FILENAME)
    console.heading("syncer status")
    if lock:
        console.success(f"Snapshot at: {lock.get('snapshot_at')}")
        console.success(f"Hostname: {lock.get('hostname')}")
    else:
        console.warning("No lock file found. Run 'backup' first.")
    return 0


def cmd_backup(pkg_dir: Path) -> int:
    console.heading("syncer backup")
    os_id, os_ver = os_info()
    u, s = capture_flatpak()
    lock: SyncLock = {
        "schema_version": SCHEMA_VERSION,
        "snapshot_at": datetime.now(tz=UTC).isoformat(),
        "hostname": socket.gethostname(),
        "os_id": os_id,
        "os_version_id": os_ver,
        "mise": capture_mise(),
        "apt": capture_apt(),
        "cargo": capture_cargo(),
        "npm_global": capture_npm_global(),
        "pnpm_global": capture_pnpm_global(),
        "pipx": capture_pipx(),
        "uv_tools": capture_uv(),
        "pip3_system": capture_pip3(),
        "go_tools": capture_go_tools(),
        "rustup_toolchains": capture_rustup(),
        "nix_profile": capture_nix(),
        "snap": capture_snap(),
        "flatpak_user": u,
        "flatpak_system": s,
    }
    pkg_dir.mkdir(parents=True, exist_ok=True)
    capture_apt_config(pkg_dir)
    capture_gnome_keys(pkg_dir)
    if has("dpkg"):
        (pkg_dir / "dpkg-selections.txt").write_text(
            run(Command(("dpkg", "--get-selections")))
        )
    lock_path = pkg_dir / LOCK_FILENAME
    atomic_write_json(lock_path, lock)
    console.success(f"Written → {lock_path}")
    git_sync(pkg_dir, push=True)
    console.counts(
        "Snapshot inventory",
        {
            name: len(entries)
            for name, entries in lock.items()
            if isinstance(entries, (dict, list)) and name != "pip3_system"
        },
    )
    return 0


def cmd_restore(pkg_dir: Path, options: RestoreOptions) -> int:
    dry = options.dry
    git_sync(pkg_dir, push=False)
    lock = load_lock(pkg_dir / LOCK_FILENAME)
    if not lock:
        console.error("No lock file found")
        return 1
    console.heading("syncer restore")
    if dry:
        console.info("Dry run: previewing restore")
    if not dry and os.geteuid() != 0:
        run(Command(("sudo", "-v")))
    restore_apt_config(pkg_dir, dry)
    restore_gnome_keys(pkg_dir, dry)
    restore_mise(lock.get("mise", {}), dry)
    restore_apt(lock["apt"], options)
    restore_cargo(lock.get("cargo", {}), dry)
    restore_npm_pnpm(NodePackages("npm", lock["npm_global"]), dry)
    restore_npm_pnpm(NodePackages("pnpm", lock["pnpm_global"]), dry)
    restore_pipx(lock.get("pipx", {}), dry)
    restore_uv(lock.get("uv_tools", []), dry)
    restore_go(lock.get("go_tools", {}), dry)
    restore_rustup(lock.get("rustup_toolchains", []), dry)
    restore_nix(lock.get("nix_profile", []), dry)
    if options.strict and not dry:
        require_command("dpkg")
        sel = pkg_dir / "dpkg-selections.txt"
        run(Command(("dpkg", "--set-selections"), sudo=True, stdin=sel.read_text()))
        run(
            Command(
                ("apt-get", "-y", "dselect-upgrade"),
                sudo=True,
                env_clear=PROXY_VARS,
            )
        )
    console.success("Restore complete")
    return 0
