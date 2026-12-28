import os
import subprocess
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
BLOCKS = PACKAGE / "blocks"


def test_installs_every_block_however_deep(tmp_path: Path) -> None:
    _block(tmp_path, "editor/neovim")
    _block(tmp_path, "desktop/audio/pipewire")

    _blocks(tmp_path, "install", ".")

    assert _ran(tmp_path) == ["install pipewire", "install neovim"]


def test_order_file_goes_first_and_the_rest_follow_by_name(tmp_path: Path) -> None:
    for name in ("audio", "branding", "essentials", "system"):
        _block(tmp_path, f"base/{name}")
    (tmp_path / "base/order").write_text("# sudo comes first\nessentials\nsystem")

    _blocks(tmp_path, "install", "base")

    assert _ran(tmp_path) == [
        "install essentials",
        "install system",
        "install audio",
        "install branding",
    ]


def test_uninstall_walks_the_order_backwards(tmp_path: Path) -> None:
    _block(tmp_path, "base/audio")
    _block(tmp_path, "base/essentials")
    (tmp_path / "base/order").write_text("essentials\naudio\n")

    _blocks(tmp_path, "uninstall", "base")

    assert _ran(tmp_path) == ["uninstall audio", "uninstall essentials"]


def test_one_block_leaves_its_siblings_alone(tmp_path: Path) -> None:
    _block(tmp_path, "terminal/kitty")
    _block(tmp_path, "terminal/tmux")

    _blocks(tmp_path, "uninstall", "terminal/kitty")

    assert _ran(tmp_path) == ["uninstall kitty"]


def test_block_runs_inside_its_own_folder(tmp_path: Path) -> None:
    block = _block(tmp_path, "my apps/telegram desktop")
    _script(block / "install", 'pwd > "$OLDPWD/where"')

    _blocks(tmp_path, "install", "my apps")

    assert (tmp_path / "where").read_text().strip() == str(block)


def test_files_inside_a_block_never_count_as_blocks(tmp_path: Path) -> None:
    _block(tmp_path, "editor/neovim")
    _block(tmp_path, "editor/neovim/home/plugin")

    _blocks(tmp_path, "install", ".")

    assert _ran(tmp_path) == ["install neovim"]


def test_failing_block_stops_the_ones_after_it(tmp_path: Path) -> None:
    _script(_block(tmp_path, "a-gcc") / "install", "exit 3")
    _block(tmp_path, "b-hyprland")

    stopped = _blocks(tmp_path, "install", ".")

    assert stopped.returncode == 1
    assert "a-gcc failed to install" in stopped.stderr
    assert _ran(tmp_path) == []


def test_missing_uninstall_shows_up_before_anything_runs(tmp_path: Path) -> None:
    (_block(tmp_path, "a-docker") / "uninstall").unlink()
    _block(tmp_path, "b-brave")

    refused = _blocks(tmp_path, "uninstall", ".")

    assert refused.returncode == 1
    assert "a-docker has no uninstall" in refused.stderr
    assert _ran(tmp_path) == []


def test_order_naming_a_missing_block_fails(tmp_path: Path) -> None:
    _block(tmp_path, "base/audio")
    (tmp_path / "base/order").write_text("essentails\naudio\n")

    refused = _blocks(tmp_path, "install", "base")

    assert refused.returncode == 1
    assert "lists essentails" in refused.stderr


def test_uninstall_without_a_folder_has_nothing_to_do(tmp_path: Path) -> None:
    refused = _blocks(tmp_path, "uninstall")

    assert refused.returncode == 1
    assert "nothing to uninstall" in refused.stderr


def test_mise_file_is_enough_for_a_block(tmp_path: Path) -> None:
    _tool(tmp_path, "tools/gh")
    config = tmp_path / ".config/mise/conf.d/osyx-gh.toml"

    installed = _with_mise(tmp_path, "install")
    assert installed.stdout == "install · tools/gh [1/1]\ngh installed\n"
    assert config.read_text() == '[tools]\ngh = "1.0.0"\n'
    assert "gh already installed" in _with_mise(tmp_path, "install").stdout

    assert "gh uninstalled" in _with_mise(tmp_path, "uninstall").stdout
    assert not config.exists()
    assert "gh not installed" in _with_mise(tmp_path, "uninstall").stdout
    assert _ran(tmp_path) == ["mise install gh", "mise uninstall gh@1.0.0"]


def test_failing_mise_never_counts_as_installed(tmp_path: Path) -> None:
    _tool(tmp_path, "tools/gh")
    (tmp_path / "broken").touch()

    stopped = _with_mise(tmp_path, "install")

    assert stopped.returncode == 1
    assert "tools/gh failed to install" in stopped.stderr
    assert not (tmp_path / ".config").exists()


def test_own_scripts_win_over_the_mise_file(tmp_path: Path) -> None:
    block = _block(tmp_path, "tools/node")
    (block / "mise.toml").write_text('[tools]\nnode = "1.0.0"\n')

    _blocks(tmp_path, "install", "tools")

    assert _ran(tmp_path) == ["install node"]


def test_installs_and_uninstalls_itself(tmp_path: Path) -> None:
    command = tmp_path / ".local/bin/blocks"

    installed = _itself("install", tmp_path)
    assert installed.stdout == "install · packages/blocks [1/1]\nblocks installed\n"
    assert command.read_bytes() == BLOCKS.read_bytes()
    assert not command.is_symlink()

    _itself("uninstall", tmp_path)
    assert not command.exists()


def test_installing_itself_twice_changes_nothing(tmp_path: Path) -> None:
    _itself("install", tmp_path)

    assert "blocks already installed" in _itself("install", tmp_path).stdout


def _itself(action: str, home: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [BLOCKS, action, "packages/blocks"],
        cwd=PACKAGE.parents[1],
        env={**os.environ, "HOME": str(home)},
        capture_output=True,
        text=True,
        check=True,
    )


def _block(root: Path, name: str) -> Path:
    block = root / name
    block.mkdir(parents=True)
    for action in ("install", "uninstall"):
        _script(block / action, f'echo "{action} {block.name}" >> "{root}/ran"')
    return block


def _tool(root: Path, name: str) -> None:
    block = root / name
    block.mkdir(parents=True)
    (block / "mise.toml").write_text(f'[tools]\n{block.name} = "1.0.0"\n')
    (root / "bin").mkdir()
    # stands in for mise, a has- file is a tool it installed
    _script(
        root / "bin/mise",
        f"""cd "{root}"
case $1 in
    where) test -e "has-$2" ;;
    current) echo 1.0.0 ;;
    install) test ! -e broken && echo "mise install $2" >> ran && touch "has-$2" ;;
    uninstall) echo "mise uninstall $2" >> ran && rm "has-${{2%@*}}" ;;
esac""",
    )


def _with_mise(root: Path, action: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [BLOCKS, action, "tools"],
        cwd=root,
        env={
            "PATH": f"{root}/bin:{os.environ['PATH']}",
            "HOME": str(root),
        },
        capture_output=True,
        text=True,
        check=False,
    )


def _script(path: Path, body: str) -> None:
    path.write_text(f"#!/bin/sh\n{body}\n")
    path.chmod(0o755)


def _blocks(folder: Path, *command: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [BLOCKS, *command], cwd=folder, capture_output=True, text=True, check=False
    )


def _ran(root: Path) -> list[str]:
    ran = root / "ran"
    return ran.read_text().splitlines() if ran.exists() else []
