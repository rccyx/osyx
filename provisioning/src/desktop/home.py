from collections.abc import Iterator, Mapping
from pathlib import Path
from tomllib import TOMLDecodeError, loads
from typing import Optional

from tui import console

from core import Files, Image, Receipt, VerificationError, read_image, run

DEFAULT_FLAVOR = "cinnabar"


class Home:
    def __init__(self, repository: Path, directory: Path):
        self.repository = repository
        self.receipt = Receipt(directory / ".local/state/osyx/provisioning/home.json")
        self.files = Files(directory, self.receipt)

    def plan(self, *, replace: bool) -> None:
        for name, image in self._source():
            path = self.files.path(name)
            current = read_image(path)
            if current == image:
                continue
            if replace or self._selected(name, current):
                console.info(f"{'replace' if current else 'copy'} {path}")
            else:
                console.info(f"preserve existing {path}")

    def apply(self, *, replace: bool) -> None:
        self.plan(replace=replace)
        for name, image in self._source():
            current = read_image(self.files.path(name))
            if replace or self._selected(name, current):
                self.files.install(name, image)
        self._flavor()

    def doctor(self) -> None:
        missing = []
        for name, image in self._source():
            path = self.files.path(name)
            current = read_image(path)
            if current == image:
                continue
            if current is None or name in self.files.changes():
                missing.append(str(path))
            else:
                console.info(f"preserved existing {path}")
        if missing:
            raise VerificationError(
                f"home files missing or changed: {', '.join(missing)}"
            )
        console.info("home files checked")

    def _flavor(self) -> None:
        flavors = self.files.path("flavors")
        names = flavors / "theme-names.toml"
        try:
            document: Mapping[str, object] = loads(names.read_text(encoding="utf-8"))
        except FileNotFoundError:
            document = {"flavor": DEFAULT_FLAVOR}
        except (OSError, UnicodeError, TOMLDecodeError) as exc:
            raise VerificationError(f"invalid {names}: {exc}") from exc
        flavor = document.get("flavor")
        if not isinstance(flavor, str):
            raise VerificationError(f"{names} has no flavor")
        console.info(f"generate {flavor} flavor")
        run(["/usr/bin/python3", flavors / "generate.py", flavor])

    def _selected(self, name: str, current: Optional[Image]) -> bool:
        return current is None or name in self.files.changes()

    def _source(self) -> Iterator[tuple[str, Image]]:
        tracked = run(
            [
                "git",
                "-c",
                f"safe.directory={self.repository}",
                "-C",
                self.repository,
                "ls-files",
                "-z",
                "--",
                "home/",
            ],
            capture=True,
        )
        if not tracked:
            raise VerificationError("checkout has no tracked home files")
        source = Files(self.repository / "home", self.receipt)
        for entry in tracked.rstrip("\0").split("\0"):
            relative = Path(entry).relative_to("home")
            image = read_image(source.path(str(relative)))
            if image is None:
                raise VerificationError(
                    f"tracked home file missing from checkout: {entry}"
                )
            yield str(relative), image
