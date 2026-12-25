import fcntl
import os
import sqlite3
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from pathlib import Path


def check(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def wait_for(predicate: Callable[[], bool], timeout: float = 10.0) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(0.025)
    raise RuntimeError("worker deadline not observed")


def _first_row(db: sqlite3.Connection, query: str) -> object:
    row: object = db.execute(query).fetchone()
    return row


def main() -> None:
    binary = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory(prefix="clock-worker-") as directory:
        env = dict(
            os.environ,
            XDG_STATE_HOME=directory,
            DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent",
        )
        state = Path(directory) / "osyx/clock"
        state.mkdir(mode=0o700, parents=True)
        file = state / "clock.db"
        file.touch(mode=0o600)
        subprocess.run([binary, "--internal-worker"], env=env, check=True, timeout=10)
        boot_id = Path("/proc/sys/kernel/random/boot_id").read_text().strip()
        boot = time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1_000_000
        wall = time.time_ns() // 1_000_000
        db = sqlite3.connect(file, timeout=5)
        db.execute("PRAGMA foreign_keys=ON")
        db.execute(
            "INSERT INTO timer VALUES (1,1,10000,10000,?,?,?,?)",
            (boot, wall, 7000, boot_id),
        )
        db.execute(
            "INSERT INTO stopwatch VALUES (1,1,1000,?,?,?,?)",
            (boot, wall, 3000, boot_id),
        )
        db.execute("INSERT INTO laps VALUES (1,1,1000,1000)")
        db.commit()
        worker = subprocess.Popen([binary, "--internal-worker"], env=env)
        try:
            time.sleep(0.15)
            with (state / ".instance.lock").open("r+b") as lock:
                fcntl.flock(lock, fcntl.LOCK_EX)
                boot = time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1_000_000
                wall = time.time_ns() // 1_000_000
                db.execute(
                    "UPDATE timer SET remaining_ms=500, "
                    "anchor_boot_ms=?,anchor_wall_ms=?,ttl_ms=4500",
                    (boot, wall),
                )
                db.commit()
            wait_for(lambda: _first_row(db, "SELECT phase FROM timer") == (3,))
            check(worker.poll() is None, "worker exited before retention deadline")
            wait_for(
                lambda: _first_row(db, "SELECT COUNT(*) FROM stopwatch") == (0,)
            )
            check(
                _first_row(db, "SELECT COUNT(*) FROM laps") == (0,),
                "laps did not cascade",
            )
            wait_for(
                lambda: _first_row(db, "SELECT COUNT(*) FROM timer") == (0,)
            )
            check(worker.wait(timeout=5) == 0, "worker failed")
            check(
                _first_row(db, "SELECT COUNT(*) FROM preferences") == (1,),
                "preferences expired",
            )
            check(
                _first_row(db, "PRAGMA journal_mode") == ("delete",),
                "unexpected journal mode",
            )
        finally:
            if worker.poll() is None:
                worker.terminate()
                worker.wait(timeout=5)
            db.close()


if __name__ == "__main__":
    main()
