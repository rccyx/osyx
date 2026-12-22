import hashlib
import os
import platform
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ORCH = ROOT / "orch"
DEPS = Path(os.environ.get("OSYX_DEPS", ROOT / ".deps"))


def debian(app: str, dev: bool) -> None:
    lists = [ORCH / "packages.deb", ROOT / "apps" / app / "packages.deb"]
    if dev:
        lists.append(ORCH / "dev-packages.deb")
    wanted = {name for path in lists for name in _lines(path)}
    installed = subprocess.run(
        ["dpkg-query", "-W", "-f", "${Package} ${db:Status-Status}\n"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.splitlines()
    missing = sorted(name for name in wanted if f"{name} installed" not in installed)
    if missing:
        _apt("update")
        _apt("install", "-y", "--no-install-recommends", *missing)


def _apt(*command: str) -> None:
    options = (
        f"APT::Snapshot={_lines(ROOT.parent / 'provisioning/debian-date')[0]}",
        f"Dir::Etc::sourcelist={ORCH / 'debian.sources'}",
        "Dir::Etc::sourceparts=-",
        "APT::Get::List-Cleanup=false",
        "APT::Update::Error-Mode=any",
    )
    flags = [flag for option in options for flag in ("-o", option)]
    subprocess.run(["sudo", "apt-get", *flags, *command], check=True)


def git() -> None:
    for line in _lines(ORCH / "packages.git"):
        name, url, commit = line.split()
        checkout = DEPS / name
        subprocess.run(["git", "init", "--quiet", checkout], check=True)
        command = ("git", "-C", checkout)
        head = subprocess.run(
            [*command, "rev-parse", "HEAD"], capture_output=True, text=True, check=False
        )
        if head.stdout.strip() != commit:
            fetch = ("fetch", "--quiet", "--depth=1", url, commit)
            subprocess.run([*command, *fetch], check=True)
            subprocess.run([*command, "checkout", "--quiet", commit], check=True)


def tar() -> None:
    DEPS.mkdir(exist_ok=True)
    for line in _lines(ORCH / "dev-packages.tar"):
        name, machine, sha256, url = line.split()
        stamp = DEPS / name / "sha256"
        if machine != platform.machine():
            continue
        if stamp.is_file() and stamp.read_text() == sha256:
            continue
        with tempfile.TemporaryDirectory(dir=DEPS) as scratch:
            archive = Path(scratch) / "archive"
            _download(url, archive)
            with archive.open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != sha256:
                    raise SystemExit(f"{name} doesn't match its checksum")
            folder = Path(scratch) / name
            folder.mkdir()
            unpack = ("tar", "--strip-components=1", "-xf", archive, "-C", folder)
            subprocess.run(unpack, check=True)
            (folder / "sha256").write_text(sha256)
            shutil.rmtree(DEPS / name, ignore_errors=True)
            folder.rename(DEPS / name)


def _download(url: str, target: Path) -> None:
    curl = ("curl", "--fail", "--silent", "--show-error", "--location")
    subprocess.run([*curl, "--output", target, url], check=True)


def _lines(path: Path) -> list[str]:
    lines = (line.split("#", 1)[0].strip() for line in path.read_text().splitlines())
    return [line for line in lines if line]
