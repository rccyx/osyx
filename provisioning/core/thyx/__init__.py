from provisioning.engine import project

__all__ = ["install", "uninstall"]

_THYX = (
    *("uv", "run", "--isolated", "--locked", "--no-dev"),
    *("--python", "/usr/bin/python3", "python", "-m", "thyx"),
)
PROJECT = project.Project(
    name="thyx",
    url="https://github.com/rccyx/thyx",
    ref="dev",
    installer=(*_THYX, "install", "--yes"),
    uninstaller=(*_THYX, "uninstall", "--yes"),
)


def install() -> bool:
    return project.install(PROJECT)


def uninstall() -> None:
    project.uninstall(PROJECT)
