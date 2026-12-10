import json
import os
import tempfile
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from fcntl import LOCK_EX, flock
from pathlib import Path
from typing import NotRequired, Optional, TypedDict, TypeGuard, cast

from core.errors import ReceiptError


class Image(TypedDict):
    kind: str
    value: str
    mode: NotRequired[int]


class Change(TypedDict):
    before: Optional[Image]
    after: str
    previous: NotRequired[str]


class ReceiptData(TypedDict, total=False):
    files: dict[str, Change]
    directories: list[str]
    settings: dict[str, str]
    apt_owned: dict[str, bool]
    apt_pending: dict[str, list[str]]
    release: str
    tree: dict[str, str]
    completed: bool


@dataclass(frozen=True)
class FileContent:
    payload: bytes
    mode: int


def atomic_write(path: Path, content: FileContent) -> None:
    fd, name = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.")
    staged = Path(name)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(content.payload)
            stream.flush()
            os.fchmod(stream.fileno(), content.mode)
            os.fsync(stream.fileno())
        staged.replace(path)
        sync_directory(path.parent)
    finally:
        staged.unlink(missing_ok=True)


def sync_directory(path: Path) -> None:
    fd = os.open(path, os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


class Receipt:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.values: ReceiptData = {}

    def load(self) -> None:
        try:
            text = self.path.read_text()
        except FileNotFoundError:
            self.values = {}
            return
        except UnicodeError as error:
            raise ReceiptError(f"cannot decode receipt {self.path}") from error
        try:
            value: object = json.loads(text)
        except json.JSONDecodeError as error:
            raise ReceiptError(f"invalid JSON in receipt {self.path}") from error
        if not _receipt(value):
            raise ReceiptError(f"invalid receipt structure in {self.path}")
        self.values = value

    def save(self) -> None:
        payload = json.dumps(self.values, indent=2, sort_keys=True) + "\n"
        atomic_write(self.path, FileContent(payload=payload.encode(), mode=0o600))

    def clear(self) -> None:
        self.path.unlink(missing_ok=True)
        self.values = {}
        if self.path.parent.is_dir():
            sync_directory(self.path.parent)

    @contextmanager
    def locked(self) -> Iterator[None]:
        self.path.parent.mkdir(parents=True, mode=0o700, exist_ok=True)
        lock = self.path.with_suffix(".lock")
        with lock.open("a") as stream:
            flock(stream, LOCK_EX)
            self.load()
            yield


def _image(value: object) -> bool:
    if not isinstance(value, dict):
        return False
    image = cast(dict[str, object], value)
    if not isinstance(image.get("value"), str):
        return False
    if image.get("kind") == "link":
        return image.keys() == {"kind", "value"}
    mode = image.get("mode")
    return (
        image.get("kind") == "file"
        and isinstance(mode, int)
        and 0 <= mode <= 0o777
        and image.keys() == {"kind", "value", "mode"}
    )


def _changes(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(name, str)
        and isinstance(change, dict)
        and {"before", "after"} <= change.keys() <= {"before", "after", "previous"}
        and ("previous" not in change or isinstance(change["previous"], str))
        and isinstance(change["after"], str)
        and (change["before"] is None or _image(change["before"]))
        for name, change in value.items()
    )


def _string_dict(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(k, str) and isinstance(v, str) for k, v in value.items()
    )


def _string_list(value: object) -> bool:
    return isinstance(value, list) and all(isinstance(v, str) for v in value)


def _apt_owned(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(name, str) and isinstance(owned, bool)
        for name, owned in cast(dict[object, object], value).items()
    )


def _apt_pending(value: object) -> bool:
    if not isinstance(value, dict):
        return False
    pending = cast(dict[object, object], value)
    return pending.keys() == {"apply", "destroy"} and all(
        _string_list(names) for names in pending.values()
    )


def _receipt(value: object) -> TypeGuard[ReceiptData]:
    return isinstance(value, dict) and all(
        key in _RECEIPT_FIELDS and _RECEIPT_FIELDS[key](field)
        for key, field in cast(dict[str, object], value).items()
    )


_RECEIPT_FIELDS: dict[str, Callable[[object], bool]] = {
    "files": _changes,
    "directories": _string_list,
    "settings": _string_dict,
    "tree": _string_dict,
    "release": lambda field: isinstance(field, str),
    "completed": lambda field: isinstance(field, bool),
    "apt_owned": _apt_owned,
    "apt_pending": _apt_pending,
}
