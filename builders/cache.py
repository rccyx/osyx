import hashlib
import json
import os
import shutil
from collections.abc import Iterator, Mapping
from contextlib import contextmanager
from dataclasses import dataclass
from fcntl import LOCK_EX, flock
from pathlib import Path

from builders.receipt import fingerprint_path
from builders.source import digest

__all__ = ["Cache", "fingerprint", "locked", "workspace"]

ROOT = Path(__file__).resolve().parent


@dataclass(frozen=True)
class Cache:
    path: Path

    @property
    def source(self) -> Path:
        return self.path / "source"

    @property
    def build(self) -> Path:
        return self.path / "build"

    @property
    def stages(self) -> Path:
        return self.path / "stage"

    def stage(self, name: str) -> Path:
        return self.stages / name

    def current(self, name: str, key: str) -> bool:
        marker = self.stages / f"{name}.key"
        stage = self.stage(name)
        return (
            marker.is_file()
            and stage.is_dir()
            and any(stage.iterdir())
            and marker.read_text().splitlines() == [key, _tree_digest(stage)]
        )

    def prepare(self, name: str) -> Path:
        self.stages.mkdir(parents=True, exist_ok=True)
        (self.stages / f"{name}.key").unlink(missing_ok=True)
        stage = self.stage(name)
        if stage.exists():
            shutil.rmtree(stage)
        stage.mkdir()
        return stage

    def complete(self, name: str, key: str) -> None:
        marker = self.stages / f"{name}.key"
        temporary = marker.with_suffix(".tmp")
        temporary.write_text(f"{key}\n{_tree_digest(self.stage(name))}\n")
        temporary.replace(marker)

    def clear(self) -> None:
        if self.path.exists():
            shutil.rmtree(self.path)


def workspace(target: str) -> Cache:
    root = Path(os.environ.get("XDG_CACHE_HOME", str(Path.home() / ".cache")))
    return Cache(root / "osyx-builders" / target)


@contextmanager
def locked(cache: Cache) -> Iterator[None]:
    cache.path.parent.mkdir(parents=True, exist_ok=True)
    with (cache.path.parent / ".lock").open("a") as lock:
        flock(lock, LOCK_EX)
        yield


def fingerprint(inputs: Mapping[str, str]) -> str:
    # changing build logic invalidates cached native artifacts
    implementation = {
        str(path.relative_to(ROOT)): digest(path)
        for path in sorted((*ROOT.rglob("*.py"), *ROOT.rglob("*.cpp")))
        if "images" not in path.relative_to(ROOT).parts
    }
    payload: dict[str, dict[str, str]] = {
        "inputs": dict(inputs),
        "implementation": implementation,
    }
    encoded = json.dumps(payload, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(encoded.encode()).hexdigest()


def _tree_digest(stage: Path) -> str:
    contents = {
        str(path.relative_to(stage)): fingerprint_path(path)
        for path in sorted(stage.rglob("*"))
        if not path.is_dir() or path.is_symlink()
    }
    return hashlib.sha256(json.dumps(contents, sort_keys=True).encode()).hexdigest()
