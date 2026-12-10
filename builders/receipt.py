import json
import os
import re
import stat
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Optional, cast

from builders.errors import BuildError
from builders.source import digest

__all__ = [
    "Receipt",
    "fingerprint_path",
    "read_receipt",
    "receipt_path",
    "write_receipt",
]

STATE = Path("/var/lib/osyx-builders")


@dataclass(frozen=True)
class Receipt:
    key: str
    files: dict[str, str]
    directories: tuple[str, ...]
    pending: dict[str, list[str]]

    def verify(self) -> None:
        if self.pending:
            raise BuildError("installation interrupted, run apply or destroy")
        for name, expected in self.files.items():
            if fingerprint_path(Path(name)) != expected:
                raise BuildError(f"installed file changed or missing: {name}")


def fingerprint_path(path: Path) -> Optional[str]:
    if path.is_symlink():
        return f"link:{os.readlink(path)}"
    if path.is_file():
        mode = stat.S_IMODE(path.stat().st_mode)
        return f"file:{mode:o}:{digest(path)}"
    if path.exists():
        return "unsupported"
    return None


def receipt_path(target: str, name: str) -> Path:
    if target not in ("gcc", "hypr"):
        raise BuildError(f"unknown builder target: {target}")
    if not re.fullmatch("[A-Za-z0-9_.-]+", name) or name in (".", ".."):
        raise BuildError(f"invalid component name: {name}")
    return STATE / target / f"{name}.json"


def read_receipt(path: Path) -> Optional[Receipt]:
    try:
        text = path.read_text()
    except FileNotFoundError:
        return None
    except UnicodeError as error:
        raise BuildError(f"cannot decode receipt: {path}") from error
    try:
        value = cast(object, json.loads(text))
    except json.JSONDecodeError as error:
        raise BuildError(f"invalid JSON in receipt: {path}") from error
    if not isinstance(value, dict):
        raise BuildError(f"invalid receipt: {path}")
    table = cast(dict[str, object], value)
    key = table.get("key")
    files = table.get("files")
    dirs = table.get("directories")
    pending = table.get("pending")
    if not isinstance(key, str) or not _strings(files) or not _list(dirs):
        raise BuildError(f"invalid receipt: {path}")
    if not _pending(pending):
        raise BuildError(f"invalid pending receipt: {path}")
    return Receipt(
        key,
        cast(dict[str, str], files),
        tuple(cast(list[str], dirs)),
        cast(dict[str, list[str]], pending),
    )


def write_receipt(path: Path, receipt: Receipt) -> None:
    payload: dict[str, object] = {
        "key": receipt.key,
        "files": receipt.files,
        "directories": receipt.directories,
        "pending": receipt.pending,
    }
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        mode="w", dir=path.parent, delete=False, prefix=".receipt-"
    ) as stream:
        temporary = Path(stream.name)
        json.dump(payload, stream, sort_keys=True, indent=2)
        stream.write("\n")
        stream.flush()
        os.fsync(stream.fileno())
        os.fchmod(stream.fileno(), 0o644)
    temporary.replace(path)
    fd = os.open(path.parent, os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def _list(value: object) -> bool:
    return isinstance(value, list) and all(
        isinstance(entry, str) for entry in cast(list[object], value)
    )


def _strings(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(name, str) and isinstance(fingerprint, str)
        for name, fingerprint in cast(dict[object, object], value).items()
    )


def _pending(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(name, str) and _list(fingerprints)
        for name, fingerprints in cast(dict[object, object], value).items()
    )
