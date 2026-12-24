from provisioning.engine import project

__all__ = ["install", "uninstall"]

PROJECT = project.Project(
    name="asryx",
    url="https://github.com/rccyx/asryx",
    # v2.0.1
    ref="323a24196b9b39ce0470f9bd11ddb79f969fa274",
    installer=("./package/install",),
    uninstaller=("./package/uninstall",),
)


def install() -> bool:
    return project.install(PROJECT)


def uninstall() -> None:
    project.uninstall(PROJECT)
