#!/usr/bin/env python3
"""Measure the apps in measure.toml and fail when one goes over its limits."""

import os
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parents[1]
FIRST_FRAME = b"Frame rendered with 'software' renderloop"
FRAME_WAIT_S = 20
SETTLE_S = 3
IDLE_S = 10


def main() -> None:
    text = (ROOT / "internals/measure.toml").read_text()
    limits = cast(dict[str, dict[str, int]], tomllib.loads(text))
    heavy = [app for app in sys.argv[1:] or limits if not _fits(app, limits[app])]
    if heavy:
        raise SystemExit(f"over the limit: {', '.join(heavy)}")


def _fits(app: str, limits: dict[str, int]) -> bool:
    folder = ROOT / "apps/apps" / app
    subprocess.run(["just", "build"], cwd=folder, check=True, capture_output=True)
    with tempfile.TemporaryDirectory(prefix="measure-") as home:
        if (folder / "config").is_dir():
            shutil.copytree(folder / "config", Path(home, ".config/osyx", app))
        costs = _measure(folder / "build/release" / app, Path(home))

    print(app)
    for name, cost in costs.items():
        limit = limits.get(name)
        over = limit is not None and cost > limit
        print(
            f"  {name:10} {cost:6}  {f'of {limit}' if limit is not None else ''}{' !' * over}"
        )
    return all(costs[name] <= limit for name, limit in limits.items())


def _measure(binary: Path, home: Path) -> dict[str, int]:
    log = home / "stderr.log"
    started = time.monotonic()
    with log.open("wb") as stderr:
        app = subprocess.Popen([binary], env=_environment(home), stderr=stderr)
    try:
        while FIRST_FRAME not in log.read_bytes():
            if app.poll() is not None or time.monotonic() - started > FRAME_WAIT_S:
                raise SystemExit(f"{binary.name} didn't open:\n{log.read_text()}")
            time.sleep(0.002)
        opens = time.monotonic() - started
        time.sleep(SETTLE_S)
        before = _wakeups(app.pid)
        time.sleep(IDLE_S)
        return {
            "opens_ms": round(opens * 1000),
            "memory_mb": _status(Path(f"/proc/{app.pid}"), "RssAnon") // 1024,
            "wakeups": _wakeups(app.pid) - before,
            "size_kb": binary.stat().st_size // 1024,
        }
    finally:
        app.kill()
        app.wait()


def _wakeups(pid: int) -> int:
    threads = Path(f"/proc/{pid}/task").iterdir()
    return sum(_status(thread, "voluntary_ctxt_switches") for thread in threads)


def _status(folder: Path, name: str) -> int:
    lines = (folder / "status").read_text().splitlines()
    return next(int(line.split()[1]) for line in lines if line.startswith(name))


def _environment(home: Path) -> dict[str, str]:
    return {
        "HOME": str(home),
        "LANG": "C.UTF-8",
        "PATH": os.defpath,
        "QT_FORCE_STDERR_LOGGING": "1",
        "QT_LOGGING_RULES": "qt.scenegraph.time.renderloop=true",
        "QT_QPA_PLATFORM": "offscreen",
        "QT_QUICK_BACKEND": "software",
        "XDG_RUNTIME_DIR": str(home),
    }


if __name__ == "__main__":
    main()
