import shutil
from pathlib import Path

import pytest

from tests.desktop import SHIPPED, Desktop


def test_personal_flavor_beats_the_shipped_one_with_its_name(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber", lookas__color="111111")
    desktop.flavor(desktop.personal / "amber", lookas__color="eeeeee")

    desktop.run("apply", "amber")

    assert "#eeeeee" in desktop.read(".config/lookas.toml")


def test_folder_without_colors_is_ignored(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    (desktop.personal / "aaa-only-a-wallpaper").mkdir()
    desktop.run("apply", "amber")

    applied = desktop.run("apply", "rotate")

    assert applied.returncode == 0
    assert desktop.active() == 'flavor = "amber"'


def test_rotate_skips_a_personal_flavor_with_broken_colors(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    broken = desktop.flavor(desktop.personal / "broken")
    (broken / "desktop.toml").write_text("[mako\nbg = ")
    desktop.run("apply", "amber")

    applied = desktop.run("apply", "rotate")

    assert applied.returncode == 0
    assert desktop.active() == 'flavor = "amber"'


def test_name_with_spaces_and_accents_works(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "café de nuit")

    applied = desktop.run("apply", "café de nuit")

    assert applied.returncode == 0
    assert desktop.active() == 'flavor = "café de nuit"'


@pytest.mark.parametrize("extension", ["jpg", "jpeg", "png", "webp"])
def test_every_image_type_becomes_the_wallpaper(tmp_path: Path, extension: str) -> None:
    desktop = Desktop(tmp_path)
    folder = desktop.flavor(desktop.personal / "lava")
    image = folder / f"background.{extension}"
    image.touch()
    desktop.command("wallpaper")

    desktop.run("apply", "lava")

    assert f"wallpaper set {image}" in desktop.calls()


def test_missing_wallpaper_keeps_the_current_one(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    desktop.command("wallpaper")

    applied = desktop.run("apply", "lava")

    assert applied.returncode == 0
    assert desktop.calls() == []


def test_desktop_uses_the_image_next_to_a_login_video(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    folder = desktop.flavor(desktop.personal / "lava")
    (folder / "background.mp4").touch()
    (folder / "background.png").touch()
    desktop.command("wallpaper")

    desktop.run("apply", "lava")

    assert desktop.calls() == [f"wallpaper set {folder / 'background.png'}"]


def test_plate_gets_the_flavor_own_texture(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    folder = desktop.flavor(desktop.personal / "lava")
    shutil.copy(SHIPPED / "malachite/texture.glsl", folder)

    desktop.run("apply", "lava")

    assert f'texture = "{folder / "texture.glsl"}"' in desktop.read(
        ".config/osyx/plate/theme.toml"
    )


def test_missing_texture_uses_cinnabar(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")

    desktop.run("apply", "lava")

    assert f'texture = "{desktop.shipped / "cinnabar/texture.glsl"}"' in desktop.read(
        ".config/osyx/plate/theme.toml"
    )


def test_login_follows_the_flavor(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    desktop.command("thyx")

    desktop.run("apply", "lava")

    assert desktop.calls() == ["thyx pick lava"]


def test_flavor_without_a_login_gets_cinder(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    desktop.command("thyx", '[ "$2" = cinder ]')

    applied = desktop.run("apply", "lava")

    assert desktop.calls() == ["thyx pick lava", "thyx pick cinder"]
    assert (applied.returncode, applied.stderr) == (0, "")
