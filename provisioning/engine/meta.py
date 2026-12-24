import hashlib
import tempfile
from pathlib import Path
from typing import Optional

from provisioning.engine.command import probe, root, run

__all__ = ["install", "uninstall"]

BRAND = Path(__file__).resolve().parents[2] / "brand"
APT = ("env", "DEBIAN_FRONTEND=noninteractive", "apt-get", "-y")


def install(directory: Path) -> bool:
    """Install osyx-<block>, a package that only depends on the block's packages."""
    name = f"osyx-{directory.name}"
    depends = ", ".join(_packages(directory / "packages"))
    # bootstrap builds osyx-essentials the same way, so keep both hashes in step.
    digest = hashlib.sha256(f"{depends}\n".encode()).hexdigest()[:8]
    version = f"{(BRAND / 'VERSION').read_text().strip()}+{digest}"
    if _installed(name) == version:
        return False
    with tempfile.TemporaryDirectory() as scratch:
        stage = Path(scratch)
        # apt reads the package as its own _apt user.
        stage.chmod(0o755)
        (stage / "root/DEBIAN").mkdir(parents=True)
        (stage / "root/DEBIAN/control").write_text(
            f"Package: {name}\n"
            f"Version: {version}\n"
            "Architecture: all\n"
            "Maintainer: OSyx <root@localhost>\n"
            f"Depends: {depends}\n"
            f"Description: OSyx {directory.name} block\n"
        )
        deb = stage / f"{name}.deb"
        run("dpkg-deb", "--root-owner-group", "--build", str(stage / "root"), str(deb))
        deb.chmod(0o644)
        root(*APT, "update")
        root(*APT, "install", "--no-install-recommends", "--allow-downgrades", str(deb))
    return True


def uninstall(directory: Path) -> bool:
    name = f"osyx-{directory.name}"
    if _installed(name) is None:
        return False
    root(*APT, "purge", name)
    root(*APT, "autoremove", "--purge")
    return True


def _packages(path: Path) -> list[str]:
    lines = (line.split("#", 1)[0].strip() for line in path.read_text().splitlines())
    return [line for line in lines if line]


def _installed(name: str) -> Optional[str]:
    status, _, version = probe(
        "dpkg-query", "-W", "-f", "${db:Status-Abbrev}|${Version}", name
    ).stdout.partition("|")
    return version if status.startswith("ii") else None
