import filecmp
import shutil
import subprocess
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
BUILT = APP / "build/release/warden"
BINARY = Path.home() / ".local/bin/warden"
SETTINGS = Path.home() / ".config/osyx/warden"
UNIT = Path.home() / ".config/systemd/user/warden.service"
GPG_BUILT = APP / "build/release/warden-gpg"
GPG_BINARY = Path.home() / ".local/bin/warden-gpg"
GPG_CONFIG = Path.home() / ".gnupg/gpg-agent.conf"
GPG_BOX = "pinentry-program"

LOGIN = APP / "pam/polkit-1"
POLKIT = Path("/etc/pam.d/polkit-1")
OURS = "# installed by OSyx warden"

BOX = APP / "sudo/login"
BOX_NAME = "warden-sudo"
SUDO_LOGINS = [Path("/etc/pam.d/sudo"), Path("/etc/pam.d/sudo-i")]
SUDO_FILES = {
    APP / "sudo/ask.py": Path("/usr/libexec/osyx/warden-sudo"),
    APP / "sudo/org.osyx.warden.policy": Path(
        "/usr/share/polkit-1/actions/org.osyx.warden.policy"
    ),
}


def _check_login() -> None:
    if POLKIT.exists() and OURS not in POLKIT.read_text():
        raise SystemExit(f"{POLKIT} isn't from warden, move it away first")


def _install_login() -> bool:
    if POLKIT.is_file() and filecmp.cmp(LOGIN, POLKIT, shallow=False):
        return False
    owner = ("-o", "root", "-g", "root", "-m", "644")
    subprocess.run(["sudo", "install", *owner, LOGIN, POLKIT], check=True)
    return True


def _install(source: Path, target: Path) -> bool:
    if (
        target.is_file()
        and not target.is_symlink()
        and filecmp.cmp(source, target, shallow=False)
    ):
        return False
    target.parent.mkdir(parents=True, exist_ok=True)
    target.unlink(missing_ok=True)
    shutil.copy(source, target)
    return True


def _install_settings() -> bool:
    SETTINGS.mkdir(parents=True, exist_ok=True)
    changed = False
    for source in (APP / "config").iterdir():
        target = SETTINGS / source.name
        if not target.exists() and not target.is_symlink():
            shutil.copy(source, target)
            changed = True
    return changed


def _install_sudo_files() -> bool:
    changed = False
    for source, target in SUDO_FILES.items():
        if target.is_file() and filecmp.cmp(source, target, shallow=False):
            continue
        mode = "755" if source.suffix == ".py" else "644"
        owner = ("-o", "root", "-g", "root", "-m", mode)
        subprocess.run(["sudo", "install", "-D", *owner, source, target], check=True)
        changed = True
    return changed


def with_box(login: str) -> str:
    lines = [line for line in login.splitlines(True) if BOX_NAME not in line]
    for number, line in enumerate(lines):
        if line.startswith(("auth", "-auth", "@include common-auth")):
            return "".join([*lines[:number], BOX.read_text(), *lines[number:]])
    raise SystemExit("sudo's login file has no auth step, it wasn't changed")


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


def _install_box() -> bool:
    changed = False
    for login in SUDO_LOGINS:
        if not login.is_file():
            continue
        text = with_box(login.read_text())
        if text != login.read_text():
            _replace(login, text)
            changed = True
    return changed


def with_gpg_box(config: str) -> str:
    lines = [line for line in config.splitlines() if not line.startswith(GPG_BOX)]
    return "\n".join([*lines, f"{GPG_BOX} {GPG_BINARY}", ""])


def _install_gpg_box() -> bool:
    config = GPG_CONFIG.read_text() if GPG_CONFIG.is_file() else ""
    text = with_gpg_box(config)
    if text == config:
        return False
    GPG_CONFIG.parent.mkdir(mode=0o700, exist_ok=True)
    GPG_CONFIG.write_text(text)
    subprocess.run(["gpgconf", "--reload", "gpg-agent"], check=True)
    return True


def _start(changed: bool) -> None:
    if not Path("/run/systemd/system").is_dir():
        return
    systemctl = ("systemctl", "--user")
    if changed:
        subprocess.run([*systemctl, "daemon-reload"], check=True)
    start = "restart" if changed else "start"
    subprocess.run([*systemctl, start, UNIT.name], check=True)


def main() -> None:
    _check_login()
    changed = [
        _install(BUILT, BINARY),
        _install(GPG_BUILT, GPG_BINARY),
        _install_gpg_box(),
        _install(APP / "systemd" / UNIT.name, UNIT),
        _install_settings(),
        _install_login(),
        _install_sudo_files(),
        _install_box(),
    ]
    _start(any(changed))
    print("warden installed" if any(changed) else "warden already installed")


if __name__ == "__main__":
    main()
