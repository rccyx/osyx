import subprocess
import sys

from .workspace import cli, destination, members, require_user, run, select


def _remove(name: str) -> None:
    paths = destination(name)
    if paths.unit and paths.unit.exists():
        run("systemctl", "--user", "stop", paths.unit.name)
        if "StateDirectory=" in paths.unit.read_text():
            run("systemctl", "--user", "clean", "--what=state", paths.unit.name)
        run("systemctl", "--user", "--no-reload", "disable", paths.unit.name)
        paths.unit.unlink()
        run("systemctl", "--user", "daemon-reload")
    paths.binary.unlink(missing_ok=True)
    print(f"{name} uninstalled", flush=True)


def main() -> None:
    require_user()
    errors: list[Exception] = []
    for name in members(select(sys.argv[1])):
        try:
            _remove(name)
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            error.add_note(f"uninstall {name}")
            errors.append(error)
    if errors:
        raise ExceptionGroup("removal failed", errors)


if __name__ == "__main__":
    cli(main)
