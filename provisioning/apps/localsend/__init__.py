from provisioning.engine import deb
from provisioning.engine.release import Release, either

__all__ = ["install", "uninstall"]

APP = deb.App(
    block="localsend",
    packages=("localsend",),
    releases=(
        # 1.19.1, 2026-12-12
        either(
            amd64=Release(
                "https://github.com/localsend/localsend/releases/"
                "download/v1.19.1/LocalSend-1.19.1-linux-x86-64.deb",
                "18b5973b332144b75470f1a28d51321da33ba698e286211226fe5278a0181ef8",
            ),
            arm64=Release(
                "https://github.com/localsend/localsend/releases/"
                "download/v1.19.1/LocalSend-1.19.1-linux-arm-64.deb",
                "de0d03fa5d00d2769009cb9f5457e25bb5268b4ba721cb55327ba965184d6095",
            ),
        ),
    ),
)


def install() -> bool:
    return deb.install(APP)


def uninstall() -> None:
    deb.uninstall(APP)
