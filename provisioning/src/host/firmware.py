from pathlib import Path


def intel() -> tuple[str, ...]:
    cpu = Path("/proc/cpuinfo").read_text()
    groups: dict[str, None] = {}
    if "GenuineIntel" in cpu:
        groups["intel-cpu"] = None
    for device in Path("/sys/bus/pci/devices").glob("*"):
        if not _is_intel(device):
            continue
        try:
            kind = (device / "class").read_text().strip()
        except FileNotFoundError:
            continue
        if kind.startswith("0x03"):
            groups["intel-gpu"] = None
        elif kind.startswith("0x0280"):
            groups["intel-wifi"] = None
        elif kind.startswith("0x0401") or kind.startswith("0x0403"):
            groups["intel-audio"] = None
    return tuple(groups)


def _is_intel(device: Path) -> bool:
    try:
        vendor = (device / "vendor").read_text()
    except FileNotFoundError:
        return False
    return vendor.strip() == "0x8086"
