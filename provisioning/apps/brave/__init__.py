from provisioning.engine import deb
from provisioning.engine.release import Release, either

__all__ = ["install", "uninstall"]

APP = deb.App(
    block="brave",
    packages=("brave-browser", "brave-keyring"),
    releases=(
        # 1.101.67, 2026-12-18
        either(
            amd64=Release(
                "https://github.com/brave/brave-browser/releases/"
                "download/v1.101.67/brave-browser_1.101.67_amd64.deb",
                "2c065f91a147dd2aedda38e45e29d485a11bbf1f50f41e64407b4f4075496a36",
            ),
            arm64=Release(
                "https://github.com/brave/brave-browser/releases/"
                "download/v1.101.67/brave-browser_1.101.67_arm64.deb",
                "94f0a2a506d95a03d7111710a1f682c4e09ce638bb62585868e98e7ec04046b2",
            ),
        ),
        # the key Brave signs its updates with. 1.20
        Release(
            "https://brave-browser-apt-release.s3.brave.com/"
            "pool/main/b/brave-keyring/brave-keyring_1.20-1.deb",
            "9ea8725ad4241e4d30bc31b0d5213c7ce24b1dcd5247875b2de1bcba8c4e9b00",
        ),
    ),
)


def install() -> bool:
    return deb.install(APP)


def uninstall() -> None:
    deb.uninstall(APP)
