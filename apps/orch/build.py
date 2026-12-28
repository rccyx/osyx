import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def source(name: str) -> Path:
    app = ROOT / "apps" / name
    return app if app.is_dir() else ROOT / "packages" / name


def folder(app: str, preset: str) -> Path:
    return source(app) / "build" / preset


def configure(app: str, preset: str) -> Path:
    directory = folder(app, preset)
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
