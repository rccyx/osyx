import argparse
import errno
import os
import stat
import subprocess
import sys
from enum import IntEnum
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Literal


class Options(argparse.Namespace):
    edit: Literal["cut", "compress", "gif"]
    source: Path
    in_place: bool
    start: str
    end: str
    crf: int


GIF_FILTER = "fps=15,split[frames][colors];[colors]palettegen[palette];[frames][palette]paletteuse"


class Exit(IntEnum):
    OK = 0
    FAILED = 1


def main() -> Exit:
    options = _parse()
    try:
        if options.in_place:
            options.source = options.source.resolve(strict=True)
        output = _output(options)
        _write(options, output)
    except subprocess.CalledProcessError as error:
        print(f"videdit: {error}", file=sys.stderr)
        return Exit.FAILED
    except OSError as error:
        print(f"videdit: {error}", file=sys.stderr)
        return Exit.FAILED

    print(output)
    return Exit.OK


def _parse() -> Options:
    parser = argparse.ArgumentParser(
        prog="videdit", description="Cut, compress, or convert a video to GIF."
    )
    edits = parser.add_subparsers(dest="edit", required=True)
    cut = edits.add_parser(
        "cut", help="extract a time range", description="Write a -cut video."
    )
    compress = edits.add_parser(
        "compress",
        help="compress a video",
        description="Write a -compressed video.",
    )
    gif = edits.add_parser(
        "gif",
        help="convert to a looping GIF",
        description="Write a looping GIF alongside the source.",
    )
    for edit in (cut, compress, gif):
        edit.add_argument("source", type=Path, metavar="VIDEO")
    for edit in (cut, compress):
        edit.add_argument(
            "--in-place", action="store_true", help="replace the original video"
        )
    gif.set_defaults(in_place=False)
    cut.add_argument("start", help="start time, e.g. 12.5, 00:01:12.5, or 12500ms")
    cut.add_argument("end", help="end time measured from the start of the video")
    compress.add_argument(
        "--crf",
        type=int,
        default=24,
        help="quality factor, lower is better (default 24)",
    )
    options = Options()
    parser.parse_args(namespace=options)
    return options


def _output(options: Options) -> Path:
    source = options.source
    if options.in_place:
        return source
    if options.edit == "gif":
        return source.with_suffix(".gif")
    suffix = "cut" if options.edit == "cut" else "compressed"
    return source.with_stem(f"{source.stem}-{suffix}")


def _write(options: Options, output: Path) -> None:
    if not options.in_place and os.path.lexists(output):
        raise FileExistsError(errno.EEXIST, os.strerror(errno.EEXIST), str(output))
    with TemporaryDirectory(prefix=".videdit-", dir=output.parent) as directory:
        staged = Path(directory).absolute() / output.name
        subprocess.run([*_ffmpeg(options), str(staged)], check=True)
        if options.in_place:
            staged.chmod(stat.S_IMODE(output.stat().st_mode))
            staged.replace(output)
        else:
            os.link(staged, output)


def _ffmpeg(options: Options) -> list[str]:
    command = [
        "ffmpeg",
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-xerror",
        "-abort_on",
        "empty_output",
    ]
    if options.edit == "cut":
        command.extend(("-ss", options.start, "-to", options.end))
    command.extend(("-i", str(options.source.absolute()), "-map", "0:V:0"))
    if options.edit == "gif":
        return [*command, "-vf", GIF_FILTER, "-loop", "0"]
    return [*command, "-map", "0:a:0?", *_encoding(options)]


def _encoding(options: Options) -> list[str]:
    crf = str(options.crf if options.edit == "compress" else 18)
    if options.source.suffix.lower() == ".webm":
        return ["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", crf, "-c:a", "libopus"]
    return [
        "-c:v",
        "libx264",
        "-vf",
        "pad=ceil(iw/2)*2:ceil(ih/2)*2",
        "-pix_fmt",
        "yuv420p",
        "-crf",
        crf,
        "-c:a",
        "aac",
    ]


if __name__ == "__main__":
    raise SystemExit(main())
