import filecmp
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

from .setup import install_dependencies, missing_packages
from .workspace import (
    COMPONENTS,
    ROOT,
    SERVICES,
    Destination,
    build,
    cli,
    config_home,
    destination,
    members,
    require_user,
    run,
    select,
)


def _replace(source: Path, target: Path) -> bool:
    mode = 0o644 if source.suffix == ".service" else 0o755
    if (
        target.exists()
        and stat.S_IMODE(target.stat().st_mode) == mode
        and filecmp.cmp(source, target, shallow=False)
    ):
        return False
    target.parent.mkdir(parents=True, exist_ok=True)
    # replace on the same filesystem so a running service keeps its old inode.
    with tempfile.TemporaryDirectory(dir=target.parent) as scratch:
        temporary = Path(scratch) / target.name
        shutil.copyfile(source, temporary)
        temporary.chmod(mode)
        temporary.replace(target)
    return True


def stage(paths: Destination, directory: Path) -> bool:
    name = paths.binary.name
    changed = _replace(directory / name / name, paths.binary)
    if paths.unit:
        changed = _replace(COMPONENTS[name] / paths.unit.name, paths.unit) or changed
    return changed


def _install(name: str) -> None:
    paths = destination(name)
    directory = build(name, "release")
    # the os installer runs this in a chroot, where nothing can start yet
    live = Path("/run/systemd/system").is_dir()
    if paths.unit and live:
        subprocess.run(
            ["systemctl", "--user", "show-environment"],
            stdout=subprocess.DEVNULL,
            check=True,
        )
    changed = stage(paths, directory)
    if paths.unit:
        run("systemctl", "--user", "enable", paths.unit.name)
    if paths.unit and live:
        run("systemctl", "--user", "restart" if changed else "start", paths.unit.name)
    print(f"{name} installed", flush=True)


def _restore_settings() -> None:
    settings = config_home() / "osyx/system.toml"
    if settings.exists():
        return
    settings.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT.parent / "home/.config/osyx/system.toml", settings)


def _prepare(scope: str, errors: list[Exception]) -> None:
    try:
        install_dependencies(scope)
    except (OSError, subprocess.CalledProcessError) as error:
        error.add_note("install system dependencies")
        errors.append(error)


def main() -> None:
    require_user()
    scope = select(sys.argv[1])
    errors: list[Exception] = []
    _prepare(scope, errors)
    check_dependencies = bool(errors)
    if SERVICES.intersection(members(scope)):
        _restore_settings()

    # a failed apt transaction can still leave other components buildable.
    for name in members(scope):
        try:
            if check_dependencies and (missing := missing_packages(name, dev=False)):
                raise ValueError(f"missing {', '.join(sorted(missing))}")
            _install(name)
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            error.add_note(f"install {name}")
            errors.append(error)
    if errors:
        raise ExceptionGroup("installation failed", errors)


if __name__ == "__main__":
    cli(main)
