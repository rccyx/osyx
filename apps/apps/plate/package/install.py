import filecmp
import shutil
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
BINARY = Path.home() / ".local/bin/plate"


def _install(source: Path, target: Path) -> bool:
    if (
        target.is_file()
        and not target.is_symlink()
        and filecmp.cmp(source, target, shallow=False)
    ):
        return False
    target.parent.mkdir(parents=True, exist_ok=True)
    target.unlink(missing_ok=True)
    shutil.copy(source, target)
    return True


def main() -> None:
    changed = _install(APP / "build/release/plate", BINARY)
    print("plate installed" if changed else "plate already installed")


if __name__ == "__main__":
    main()
