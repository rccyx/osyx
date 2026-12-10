#!/usr/bin/env python3
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIMITS = {
    ".cpp": 350,
    ".hpp": 260,
    ".c": 350,
    ".h": 260,
    ".cc": 350,
    ".cxx": 350,
    ".hh": 260,
    ".hxx": 260,
    ".qml": 350,
}

if len(sys.argv) != 2:
    sys.exit("usage: check-line-limits.py <package>")

package = ROOT / sys.argv[1]
if (
    package.parent != ROOT
    or package.is_symlink()
    or not (package / "CMakeLists.txt").is_file()
):
    sys.exit(f"invalid package: {sys.argv[1]}")

violations: list[str] = []
checked = 0

for base in ("src", "include", "tests", "benchmarks"):
    for path in (package / base).rglob("*"):
        if not path.is_file() or path.is_symlink() or path.suffix not in LIMITS:
            continue

        checked += 1
        lines = path.read_text(encoding="utf-8").splitlines()
        limit = LIMITS[path.suffix]

        if len(lines) > limit:
            violations.append(
                f"{path.relative_to(package)} has {len(lines)} lines, limit {limit}"
            )

if checked == 0:
    sys.exit("line-limit check failed: 0 files checked")

if violations:
    details = "\n".join(f"  - {violation}" for violation in violations)
    raise SystemExit(f"line-limit violations:\n{details}")

print(f"line limits ok ({checked} files checked)")
