import os
import shutil
import tomllib
from pathlib import Path
from typing import Optional, cast

HOME = Path.home()
BINARY = HOME / ".local/bin/voice-recorder"
STATE = HOME / ".local/state/osyx/voice-recorder"
CONFIG = HOME / ".config/osyx/voice-recorder/config.toml"


def _remove_log() -> None:
    if runtime := os.environ.get("XDG_RUNTIME_DIR"):
        (Path(runtime) / "osyx/voice-recorder.log").unlink(missing_ok=True)


def _recordings() -> Optional[Path]:
    if not CONFIG.is_file():
        return None
    config = cast(dict[str, object], tomllib.loads(CONFIG.read_text()))
    folder = Path(str(config["folder"])).expanduser()
    return folder if any(folder.glob("*.opus")) else None


def main() -> None:
    installed = BINARY.exists() or BINARY.is_symlink() or STATE.exists()
    BINARY.unlink(missing_ok=True)
    if STATE.exists():
        shutil.rmtree(STATE)
    _remove_log()
    print("voice-recorder uninstalled" if installed else "voice-recorder not installed")
    if folder := _recordings():
        print(f"the recordings are still in {folder}")


if __name__ == "__main__":
    main()
