from provisioning.branding import icons, release

__all__ = ["install", "uninstall"]


def install() -> bool:
    # both run every time, so a removed icon comes back even when os-release is fine.
    branded = release.install()
    return icons.install() or branded


def uninstall() -> None:
    icons.uninstall()
    release.uninstall()
