import os
import subprocess
from pathlib import Path

BINARY = Path.home() / ".local/bin/warden"
UNIT = Path.home() / ".config/systemd/user/warden.service"
GPG_BINARY = Path.home() / ".local/bin/warden-gpg"
GPG_CONFIG = Path.home() / ".gnupg/gpg-agent.conf"
POLKIT = Path("/etc/pam.d/polkit-1")
OURS = "# installed by OSyx warden"

BOX_NAME = "warden-sudo"
SUDO_LOGINS = [Path("/etc/pam.d/sudo"), Path("/etc/pam.d/sudo-i")]
SUDO_FILES = [
    Path("/usr/libexec/osyx/warden-sudo"),
    Path("/usr/share/polkit-1/actions/org.osyx.warden.policy"),
]


def without_box(login: str) -> str:
    return "".join(line for line in login.splitlines(True) if BOX_NAME not in line)


def _replace(login: Path, text: str) -> None:
    fresh = login.with_name(f"{login.name}.warden-new")
    owner = ("-o", "root", "-g", "root", "-m", "644")
    subprocess.run(
        ["sudo", "install", *owner, "/dev/stdin", fresh],
        input=text.encode(),
        check=True,
    )
    if fresh.read_text() != text:
        raise SystemExit(f"{fresh} came out wrong, {login} wasn't changed")
    subprocess.run(["sudo", "mv", "-fT", fresh, login], check=True)


def _remove_box() -> bool:
    removed = False
    for login in SUDO_LOGINS:
        if not login.is_file() or BOX_NAME not in login.read_text():
            continue
        _replace(login, without_box(login.read_text()))
        removed = True
    return removed


def _remove_sudo_files() -> bool:
    installed = [file for file in SUDO_FILES if file.exists()]
    if installed:
        subprocess.run(["sudo", "rm", *installed], check=True)
        folder = SUDO_FILES[0].parent
        subprocess.run(
            ["sudo", "rmdir", "--ignore-fail-on-non-empty", folder], check=True
        )
    return bool(installed)


def _remove_login() -> bool:
    if not POLKIT.is_file() or OURS not in POLKIT.read_text():
        return False
    subprocess.run(["sudo", "rm", POLKIT], check=True)
    return True


def without_gpg_box(config: str) -> str:
    return "".join(
        line for line in config.splitlines(True) if str(GPG_BINARY) not in line
    )


def _remove_gpg_box() -> bool:
    config = GPG_CONFIG.read_text() if GPG_CONFIG.is_file() else ""
    if str(GPG_BINARY) not in config:
        return False
    GPG_CONFIG.write_text(without_gpg_box(config))
    subprocess.run(["gpgconf", "--reload", "gpg-agent"], check=True)
    return True


def _remove(binary: Path) -> bool:
    installed = binary.exists() or binary.is_symlink()
    binary.unlink(missing_ok=True)
    return installed


def _remove_unit() -> bool:
    if not UNIT.exists():
        return False
    systemctl = ("systemctl", "--user")
    subprocess.run([*systemctl, "stop", UNIT.name], check=True)
    UNIT.unlink()
    subprocess.run([*systemctl, "daemon-reload"], check=True)
    return True


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        for name in ("warden", "warden-gpg"):
            (Path(runtime) / f"osyx/{name}.log").unlink(missing_ok=True)


def main() -> None:
    removed = [
        _remove_box(),
        _remove_sudo_files(),
        _remove_login(),
        _remove_unit(),
        _remove(BINARY),
        _remove_gpg_box(),
        _remove(GPG_BINARY),
    ]
    _remove_log()
    print("warden uninstalled" if any(removed) else "warden not installed")


if __name__ == "__main__":
    main()
