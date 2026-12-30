from apps.apps.warden.package.install import GPG_BINARY, with_gpg_box
from apps.apps.warden.package.uninstall import without_gpg_box

CONFIG = "default-cache-ttl 604800\nmax-cache-ttl 604800\n"


def test_gpg_gets_our_box_and_keeps_its_settings() -> None:
    assert with_gpg_box(CONFIG) == f"{CONFIG}pinentry-program {GPG_BINARY}\n"


def test_another_box_is_replaced() -> None:
    other = f"pinentry-program /usr/bin/pinentry-gnome3\n{CONFIG}"
    assert with_gpg_box(other) == with_gpg_box(CONFIG)


def test_second_install_changes_nothing() -> None:
    assert with_gpg_box(with_gpg_box(CONFIG)) == with_gpg_box(CONFIG)


def test_missing_last_line_break_is_no_problem() -> None:
    assert with_gpg_box(CONFIG.rstrip()) == with_gpg_box(CONFIG)


def test_uninstall_leaves_the_rest() -> None:
    assert without_gpg_box(with_gpg_box(CONFIG)) == CONFIG
