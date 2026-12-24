from provisioning.engine import deb
from provisioning.engine.release import Release, either

__all__ = ["install", "uninstall"]

APP = deb.App(
    block="vscode",
    packages=("code",),
    releases=(
        # 1.151.1, 2026-12-19
        either(
            amd64=Release(
                "https://vscode.download.prss.microsoft.com/dbazure/download/stable/"
                "5333c1dd678257d8b3d71cbd683e0923ad2d3d0d/code_1.151.1-1797643246_amd64.deb",
                "a640c30d7111d6d0bddf9e8aa3ebec9a9a541a43d2299453eb75ad77123f7d93",
            ),
            arm64=Release(
                "https://vscode.download.prss.microsoft.com/dbazure/download/stable/"
                "5333c1dd678257d8b3d71cbd683e0923ad2d3d0d/code_1.151.1-1797642995_arm64.deb",
                "16d0eb1e2c41cb04c049dfb140017bc4123321b2408388ef57f3ef1f384945ee",
            ),
        ),
    ),
)


def install() -> bool:
    return deb.install(APP)


def uninstall() -> None:
    deb.uninstall(APP)
