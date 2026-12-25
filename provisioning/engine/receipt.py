import json
from pathlib import Path
from typing import TypeGuard, cast

from provisioning.engine.command import root, write

__all__ = ["STATE", "Receipt", "exists", "forget", "read", "record", "save"]

type Receipt = dict[str, list[str]]

STATE = Path("/var/lib/osyx")


def read(block: str) -> Receipt:
    path = _path(block)
    try:
        text = path.read_text()
    except FileNotFoundError:
        return {}
    value = cast(object, json.loads(text))
    if not _receipt(value):
        raise ValueError(f"invalid receipt: {path}")
    return value


def save(block: str, receipt: Receipt) -> None:
    """Merge into the stored receipt, keeping what earlier runs recorded first."""
    merged = read(block)
    for key, values in receipt.items():
        known = merged.get(key, [])
        added = [value for value in values if value not in known]
        if added:
            merged[key] = known + added
    if merged:
        _write(block, merged)


def record(block: str, receipt: Receipt) -> None:
    """Replace what the receipt says, for what's true now, like a pinned release."""
    _write(block, read(block) | receipt)


def exists(block: str) -> bool:
    return _path(block).is_file()


def forget(block: str) -> None:
    root("rm", "-rf", "--", str(STATE / block))
    if STATE.is_dir() and not any(STATE.iterdir()):
        root("rmdir", "--", str(STATE))


def _write(block: str, receipt: Receipt) -> None:
    write(_path(block), json.dumps(receipt, indent=2, sort_keys=True) + "\n")


def _path(block: str) -> Path:
    return STATE / block / "receipt.json"


def _receipt(value: object) -> TypeGuard[Receipt]:
    if not isinstance(value, dict):
        return False
    table = cast(dict[object, object], value)
    return all(isinstance(key, str) and _strings(entry) for key, entry in table.items())


def _strings(value: object) -> bool:
    if not isinstance(value, list):
        return False
    return all(isinstance(entry, str) for entry in cast(list[object], value))
