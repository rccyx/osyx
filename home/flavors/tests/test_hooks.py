import shutil
from pathlib import Path

import pytest

from tests.desktop import HOOKS, Desktop, script

SETTINGS = """\
{
    // keep my font
    "editor.fontSize": 15,
    "workbench.colorTheme": "Dracula",
    "terminal.integrated.fontSize": 14
}
"""


def test_hook_gets_the_name_and_folder(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    folder = desktop.flavor(desktop.personal / "lava")
    script(desktop.hooks / "zed", 'printf "%s|%s" "$1" "$2" > "$HOME/zed"')

    desktop.run("apply", "lava")

    assert desktop.read("zed") == f"lava|{folder}"


def test_hook_sees_the_finished_desktop(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava", lookas__color="12ab9f")
    script(
        desktop.hooks / "copy",
        'while read -r line; do echo "$line"; done '
        '< "$HOME/.config/lookas.toml" > "$HOME/seen"',
    )

    desktop.run("apply", "lava")

    assert "#12ab9f" in desktop.read("seen")


def test_failing_hook_warns_and_the_next_one_still_runs(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    script(desktop.hooks / "a-broken", "exit 3")
    script(desktop.hooks / "b-good", 'echo ran > "$HOME/good"')

    applied = desktop.run("apply", "lava")

    assert applied.returncode == 0
    assert "a-broken" in applied.stderr
    assert desktop.read("good") == "ran\n"


def test_stuck_hook_is_cut_off_and_the_next_one_still_runs(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    script(desktop.hooks / "a-stuck", "exec sleep 60")
    script(desktop.hooks / "b-good", 'echo ran > "$HOME/good"')

    applied = desktop.run("apply", "lava")

    assert applied.returncode == 0
    assert "a-stuck" in applied.stderr
    assert desktop.read("good") == "ran\n"


def test_file_that_is_not_executable_is_skipped_quietly(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    script(desktop.hooks / "off", 'echo ran > "$HOME/off"')
    (desktop.hooks / "off").chmod(0o644)

    applied = desktop.run("apply", "lava")

    assert applied.stderr == ""
    assert not (desktop.home / "off").exists()


def test_script_inside_a_flavor_never_runs(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    folder = desktop.flavor(desktop.personal / "lava")
    script(folder / "nvim", 'echo ran > "$HOME/evil"')
    (folder / "hooks").mkdir()
    script(folder / "hooks/nvim", 'echo ran > "$HOME/evil"')

    desktop.run("apply", "lava")

    assert not (desktop.home / "evil").exists()


def test_first_install_runs_the_hooks(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.shipped / "cinnabar")
    shutil.copy(HOOKS / "nvim", desktop.hooks)

    desktop.run("init", "cinnabar")

    assert desktop.read(".local/state/osyx/nvim/theme") == "ashen\n"


def test_nvim_uses_vague_for_a_flavor_it_does_not_know(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    shutil.copy(HOOKS / "nvim", desktop.hooks)

    desktop.run("apply", "lava")

    assert desktop.read(".local/state/osyx/nvim/theme") == "vague\n"


@pytest.mark.parametrize("editor", ["VSCodium", "Code"])
def test_vscode_goes_back_to_atom_one_dark_and_keeps_the_rest(
    tmp_path: Path, editor: str
) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    shutil.copy(HOOKS / "vscode", desktop.hooks)
    settings = desktop.home / f".config/{editor}/User/settings.json"
    settings.parent.mkdir(parents=True)
    settings.write_text(SETTINGS)

    desktop.run("apply", "lava")

    assert settings.read_text() == SETTINGS.replace("Dracula", "Atom One Dark")


@pytest.mark.parametrize("editor", ["VSCodium", "Code"])
def test_vscode_keeps_linked_settings_linked(tmp_path: Path, editor: str) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    shutil.copy(HOOKS / "vscode", desktop.hooks)
    dotfile = desktop.home / "dotfiles.json"
    dotfile.write_text(SETTINGS)
    settings = desktop.home / f".config/{editor}/User/settings.json"
    settings.parent.mkdir(parents=True)
    settings.symlink_to(dotfile)

    desktop.run("apply", "lava")

    assert settings.is_symlink()
    assert "Atom One Dark" in dotfile.read_text()


def test_vscode_stays_quiet_when_vscode_was_never_opened(tmp_path: Path) -> None:
    desktop = Desktop(tmp_path)
    desktop.flavor(desktop.personal / "lava")
    shutil.copy(HOOKS / "vscode", desktop.hooks)

    applied = desktop.run("apply", "lava")

    assert applied.stderr == ""
    assert not (desktop.home / ".config/Code").exists()
    assert not (desktop.home / ".config/VSCodium").exists()
