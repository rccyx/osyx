import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def configure(app: str, preset: str) -> Path:
    directory = ROOT / "apps" / app / "build" / preset
    subprocess.run(
        ["cmake", "--preset", preset, "-B", directory, f"-DAPP={app}"],
        cwd=ROOT,
        check=True,
    )
    return directory


def build(app: str, preset: str) -> Path:
    directory = configure(app, preset)
    subprocess.run(["cmake", "--build", directory], check=True)
    return directory


def test(app: str, preset: str) -> None:
    subprocess.run(
        ["ctest", "--output-on-failure", "--no-tests=error"],
        cwd=build(app, preset),
        check=True,
    )
