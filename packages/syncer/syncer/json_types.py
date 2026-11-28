import json
from typing import cast

__all__ = ["array_items", "decode", "object_fields", "text"]


def array_items(value: object) -> list[object]:
    if not isinstance(value, list):
        raise ValueError("expected a JSON array")
    return cast(list[object], value)


def decode(contents: str) -> object:
    return cast(object, json.loads(contents))


def object_fields(value: object) -> dict[str, object]:
    if not isinstance(value, dict):
        raise ValueError("expected a JSON object")
    return cast(dict[str, object], value)


def text(value: object) -> str:
    if not isinstance(value, str):
        raise ValueError("expected a JSON string")
    return value
