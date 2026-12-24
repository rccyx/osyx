from provisioning.engine import deb
from provisioning.engine.release import Release, either

__all__ = ["install", "uninstall"]

POOL = "https://download.docker.com/linux/debian/dists/trixie/pool/stable"
AMD64 = f"{POOL}/amd64"
ARM64 = f"{POOL}/arm64"
APP = deb.App(
    block="docker",
    packages=(
        "docker-ce",
        "docker-ce-cli",
        "containerd.io",
        "docker-buildx-plugin",
        "docker-compose-plugin",
        "docker-ce-rootless-extras",
    ),
    releases=(
        # the engine. 29.10.2, 2026-12-11
        either(
            amd64=Release(
                f"{AMD64}/docker-ce_29.10.2-1~debian.13~trixie_amd64.deb",
                "65d17c2375af8ad5279245b3aa47ffa353321d4de1c25eabe17f8b1e42519d4c",
            ),
            arm64=Release(
                f"{ARM64}/docker-ce_29.10.2-1~debian.13~trixie_arm64.deb",
                "a6b8b81a10a6cb8d0e1da9ba3de6b86a84749eccb73f31ed77466f389d7a8ec8",
            ),
        ),
        # the docker command. 29.10.2, 2026-12-11
        either(
            amd64=Release(
                f"{AMD64}/docker-ce-cli_29.10.2-1~debian.13~trixie_amd64.deb",
                "30db99b3dd3b948e9c18749307fdcaf55724c26f5b7a6a7a029dc0eb1ec95f67",
            ),
            arm64=Release(
                f"{ARM64}/docker-ce-cli_29.10.2-1~debian.13~trixie_arm64.deb",
                "3e06b164e51ed3cb233f21de5a875f99b9222cb872198c6a0cd70860d224bb1b",
            ),
        ),
        # runs the containers. 2.4.3, 2026-12-11
        either(
            amd64=Release(
                f"{AMD64}/containerd.io_2.4.3-1~debian.13~trixie_amd64.deb",
                "2980f0c5ed7b2f2166032c378a1f9b51ffe06a69cdfc8b4a7f3c7d4d3e2c6bed",
            ),
            arm64=Release(
                f"{ARM64}/containerd.io_2.4.3-1~debian.13~trixie_arm64.deb",
                "c39b255ba5f4852e412088a0d61eaf62faa1b9046409938ad2ba3a68ff36cac1",
            ),
        ),
        # builds images. 0.39.1, 2026-11-23
        either(
            amd64=Release(
                f"{AMD64}/docker-buildx-plugin_0.39.1-1~debian.13~trixie_amd64.deb",
                "23ce9f5e567db2c482c4d62d9e3816d6adc27776b1459905ecfef89bbee52008",
            ),
            arm64=Release(
                f"{ARM64}/docker-buildx-plugin_0.39.1-1~debian.13~trixie_arm64.deb",
                "bb17bfd58460c201fd37cf3db51f05934d29397b120e380c076be41457d48522",
            ),
        ),
        # docker compose. 5.8.1, 2026-11-30
        either(
            amd64=Release(
                f"{AMD64}/docker-compose-plugin_5.8.1-1~debian.13~trixie_amd64.deb",
                "94ba7becf78e18a02ce29f1d6d33a9baef0b71de040865130c5a37202387cf31",
            ),
            arm64=Release(
                f"{ARM64}/docker-compose-plugin_5.8.1-1~debian.13~trixie_arm64.deb",
                "9a1f6fa6c63624a88f0e4eee40ed727e9e31de934e98462f4ece68b37ab4f016",
            ),
        ),
        # runs docker without root. 29.10.2, 2026-12-11
        either(
            amd64=Release(
                f"{AMD64}/docker-ce-rootless-extras_29.10.2-1~debian.13~trixie_amd64.deb",
                "3e6d359249e4421bd43cdbb051ff7d59ab4d93ac2f28c7ce7a86636b76a3ae30",
            ),
            arm64=Release(
                f"{ARM64}/docker-ce-rootless-extras_29.10.2-1~debian.13~trixie_arm64.deb",
                "22dd3400519e1d26ec8e0f039344e43c5af347456bdf6ea1fa7a4898bed2efc9",
            ),
        ),
    ),
)


def install() -> bool:
    return deb.install(APP)


def uninstall() -> None:
    deb.uninstall(APP)
