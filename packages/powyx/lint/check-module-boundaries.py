#!/usr/bin/env python3
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "src"
INCLUDE = re.compile(r'^\s*#\s*include\s+"([^"]+)"')

MODULES = {
    "app": {"config", "platform", "ui", "model", "jobs"},
    "config": {"model"},
    "ui": {"model", "jobs"},
    "jobs": {"model"},
    "model": set(),
    "platform": set(),
}

violations: list[str] = []
checked = 0

for path in list(SRC.rglob("*.hpp")) + list(SRC.rglob("*.cpp")):
    rel = path.relative_to(SRC)
    owner = rel.parts[0] if len(rel.parts) > 1 else ""

    if owner not in MODULES:
        continue

    checked += 1

    for line_no, line in enumerate(path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
        match = INCLUDE.match(line)
        if not match:
            continue

        target = match.group(1).split("/", 1)[0]
        if target in MODULES and target != owner and target not in MODULES[owner]:
            violations.append(f"{path.relative_to(ROOT)}:{line_no}: {owner} may not include {target}")

if checked == 0:
    print("module-boundary check failed: 0 files checked", file=sys.stderr)
    sys.exit(1)

if violations:
    print("module-boundary violations:", file=sys.stderr)
    for violation in violations:
        print(f"  - {violation}", file=sys.stderr)
    sys.exit(1)

print(f"module boundaries ok ({checked} files checked)")
