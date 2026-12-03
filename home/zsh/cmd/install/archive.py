import shutil
import stat
import tarfile
import zipfile
from pathlib import Path, PurePosixPath
from tempfile import TemporaryDirectory

from . import InstallError, run, suffix_of


def extract(source: Path, stage: Path) -> None:
    match suffix_of(source):
        case ".zip":
            _extract_zip(source, stage)
        case ".7z":
            run(
                [
                    "bsdtar",
                    "--no-same-permissions",
                    "-xf",
                    str(source),
                    "-C",
                    str(stage),
                ]
            )
            _validate_tree(stage)
        case ".tar.zst" | ".tzst":
            with TemporaryDirectory(prefix=".unpack-", dir=stage.parent) as temporary:
                archive = Path(temporary) / "payload.tar"
                run(["zstd", "-d", "-q", "-o", str(archive), "--", str(source)])
                _extract_tar(archive, stage)
        case _:
            _extract_tar(source, stage)


def _extract_tar(source: Path, stage: Path) -> None:
    with tarfile.open(source) as archive:
        archive.extractall(stage, filter="data")


def _extract_zip(source: Path, stage: Path) -> None:
    with zipfile.ZipFile(source) as archive:
        for member in archive.infolist():
            relative = PurePosixPath(member.filename)
            mode = member.external_attr >> 16
            if relative.is_absolute() or ".." in relative.parts or stat.S_ISLNK(mode):
                raise InstallError(f"unsafe ZIP entry: {member.filename!r}")
            path = stage / relative
            if member.is_dir():
                path.mkdir(parents=True, exist_ok=True)
                continue
            path.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(member) as content, path.open("xb") as extracted:
                shutil.copyfileobj(content, extracted)
            path.chmod(0o644 | (mode & 0o111))


def _validate_tree(stage: Path) -> None:
    for path in stage.rglob("*"):
        mode = path.lstat().st_mode
        if stat.S_ISLNK(mode):
            if not path.resolve().is_relative_to(stage.resolve()):
                raise InstallError(
                    f"archive link escapes staging: {path.relative_to(stage)}"
                )
        elif not (stat.S_ISREG(mode) or stat.S_ISDIR(mode)):
            raise InstallError(f"unsupported archive entry: {path.relative_to(stage)}")
