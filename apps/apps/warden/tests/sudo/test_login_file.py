from apps.apps.warden.package.install import with_box
from apps.apps.warden.package.uninstall import without_box

DEBIAN = """#%PAM-1.0

# Set up user limits from /etc/security/limits.conf.
session    required   pam_limits.so

@include common-auth
@include common-account
@include common-session-noninteractive
"""


def _steps(login: str) -> list[str]:
    return [line for line in login.splitlines() if line and not line.startswith("#")]


def test_box_comes_right_before_the_terminal() -> None:
    steps = _steps(with_box(DEBIAN))

    assert steps[1].endswith("/usr/libexec/osyx/warden-sudo ask")
    assert steps[2].endswith("/usr/libexec/osyx/warden-sudo stopped")
    assert steps[3] == "@include common-auth"


def test_only_a_yes_gets_in_and_a_failure_changes_nothing() -> None:
    steps = _steps(with_box(DEBIAN))

    assert steps[1].startswith("auth [success=done default=ignore] pam_exec.so ")
    assert steps[2].startswith("auth [success=die default=ignore] pam_exec.so ")


def test_installing_again_changes_nothing() -> None:
    assert with_box(with_box(DEBIAN)) == with_box(DEBIAN)


def test_uninstalling_brings_back_every_byte() -> None:
    edited = DEBIAN.replace("@include common-auth", "auth required pam_own.so")

    assert without_box(with_box(DEBIAN)) == DEBIAN
    assert without_box(with_box(edited)) == edited
