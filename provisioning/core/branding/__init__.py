from provisioning.core.branding import icons, release

__all__ = ["install"]


def install() -> bool:
    # both run every time, so a removed icon comes back even when os-release is fine.
    branded = release.install()
    return icons.install() or branded
