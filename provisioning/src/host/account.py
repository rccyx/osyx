import os
import pwd
import re
from pathlib import Path

from core import HostError


def account(user: str) -> pwd.struct_passwd:
    name = user or os.environ.get("SUDO_USER") or pwd.getpwuid(os.getuid()).pw_name
    if not re.fullmatch(r"[a-z_][a-z0-9_-]*", name):
        raise HostError(f"invalid workstation user: {name}")
    try:
        value = pwd.getpwnam(name)
    except KeyError as exc:
        raise HostError(f"create the workstation user first: {name}") from exc
    if value.pw_uid == 0 or not Path(value.pw_dir).is_dir():
        raise HostError(
            "specify an existing non-root workstation account with --user",
        )
    if os.getuid() not in (0, value.pw_uid):
        raise HostError("run as root or the selected workstation user")
    return value
