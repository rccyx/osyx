from pathlib import Path

import pytest

from tests.desktop import EXAMPLES, SHIPPED, Desktop

FLAVORS = sorted([*SHIPPED.glob("*/"), *EXAMPLES.glob("*/")])


@pytest.mark.parametrize(
    "section",
    [
        ("starship__os_bg", ".config/starship.toml"),
        ("tmux__host_bg", ".tmux.conf"),
        ("hyprland__active_border", ".config/hypr/theme.lua"),
        ("mako__bg", ".config/mako/config"),
        ("dircolors__dir", ".dircolors"),
        ("tui__accent", ".config/osyx/tui/theme.toml"),
        ("powyx__confirm", ".config/osyx/powyx/theme.toml"),
        ("clock__accent", ".config/osyx/clock/theme.toml"),
        ("ctrlyx__gauge", ".config/osyx/ctrlyx/theme.toml"),
        ("lookas__color", ".config/lookas.toml"),
        ("bootscreen__accent", ".config/osyx/bootscreen/theme.toml"),
        ("plate__body", ".config/osyx/plate/theme.toml"),
    ],
)
def test_each_section_colors_its_own_app(
    tmp_path: Path, section: tuple[str, str]
) -> None:
    desktop = Desktop(tmp_path)
    color, file = section
    desktop.flavor(desktop.shipped / "plain")
    desktop.flavor(desktop.shipped / "marked", **{color: "12ab9f"})

    desktop.run("apply", "plain")
    before = desktop.read(file)
    desktop.run("apply", "marked")

    assert desktop.read(file) != before


@pytest.mark.parametrize(
    "folder",
    FLAVORS,
    ids=[folder.name for folder in FLAVORS],
)
def test_every_flavor_in_the_repo_has_all_the_colors(
    tmp_path: Path, folder: Path
) -> None:
    desktop = Desktop(tmp_path)
    (desktop.personal / folder.name).symlink_to(folder)

    applied = desktop.run("apply", folder.name)

    assert (applied.returncode, applied.stderr) == (0, "")


def test_switching_remembers_the_active_flavor(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")

    desktop.run("apply", "amber")

    assert desktop.active() == 'flavor = "amber"'


def test_unknown_flavor_keeps_the_current_one(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    desktop.run("apply", "amber")

    applied = desktop.run("apply", "ambre")

    assert applied.returncode == 1
    assert "ambre" in applied.stderr
    assert desktop.active() == 'flavor = "amber"'


def test_missing_color_is_named_and_changes_nothing(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    broken = desktop.flavor(desktop.shipped / "broken", mako__bg="ff0000")
    colors = (broken / "desktop.toml").read_text()
    (broken / "desktop.toml").write_text(
        colors.replace("[lookas]\ncolor", "[lookas]\ncolour")
    )
    desktop.run("apply", "amber")
    before = desktop.read(".config/mako/config")

    applied = desktop.run("apply", "broken")

    assert applied.returncode == 1
    assert "lookas_color" in applied.stderr
    assert desktop.read(".config/mako/config") == before
    assert desktop.active() == 'flavor = "amber"'


def test_rotate_mixes_personal_and_shipped_alphabetically(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    desktop.flavor(desktop.shipped / "sable")
    desktop.flavor(desktop.personal / "lava")
    desktop.run("apply", "amber")

    desktop.run("apply", "rotate")

    assert desktop.active() == 'flavor = "lava"'


def test_rotate_starts_over_after_the_last_one(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    desktop.flavor(desktop.shipped / "sable")
    desktop.run("apply", "sable")

    desktop.run("apply", "rotate")

    assert desktop.active() == 'flavor = "amber"'


def test_rotate_works_when_the_active_flavor_was_deleted(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "amber")
    desktop.flavor(desktop.shipped / "sable")
    gone = desktop.flavor(desktop.personal / "lava")
    desktop.run("apply", "lava")
    (gone / "desktop.toml").unlink()

    applied = desktop.run("apply", "rotate")

    assert applied.returncode == 0
    assert desktop.active() == 'flavor = "amber"'


def test_init_keeps_config_files_that_already_exist(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "cinnabar")
    (desktop.home / ".tmux.conf").write_text("set -g mouse on\n")

    desktop.run("init", "cinnabar")

    assert desktop.read(".tmux.conf") == "set -g mouse on\n"
    assert (desktop.home / ".config/mako/config").is_file()
