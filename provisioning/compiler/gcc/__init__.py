from provisioning.engine import builder

__all__ = ["install", "uninstall"]


def install() -> bool:
    return builder.install("gcc", "gcc")


def uninstall() -> None:
    builder.uninstall("gcc")
