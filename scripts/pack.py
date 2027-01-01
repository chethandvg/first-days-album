# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
"""Pack rendered tracks for people: FLAC and MP3 instead of WAV, and the small files beside them as they are.

    first-days render all --out album
    python scripts/pack.py album release

Every FLAC is decoded again and has to give its WAV file to the byte, whose hash stands in the record: HOW-TO-CHECK.txt,
which is written beside the files, tells how a listener does the same and lets `first-days check` compare. The MP3 files
are made by LAME through ffmpeg; the patents on MP3 have run out, and LAME's licence asks nothing of the files it makes.
Needs Python 3.10 or later and ffmpeg.
"""

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

# With these options ffmpeg writes the very WAV file that `first-days render` wrote: a plain header and the samples.
PLAIN = ["-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact"]

HOW_TO_CHECK = """How to check a track of this release

Every track comes with a record (NAME.record.json): what was asked for, with which version of the program it was
made, and the SHA-256 of every file. The record names the WAV file, which is packed here as FLAC without loss. Put the
files of one track into one folder, take the WAV file out of the FLAC and let the command make everything again:

{lines}
    first-days check .

It says ok for every line and PASS at the end. It needs ffmpeg and first-days {version}:

    cargo install first-days-album --version {version}

The MP3 file is only for listening and is not checked.
"""


def ffmpeg(*args: str) -> bytes:
    return subprocess.run(
        ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *args], check=True, capture_output=True
    ).stdout


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("album", type=Path, help="the folder that `first-days render` wrote")
    ap.add_argument("out", type=Path)
    a = ap.parse_args()
    records = sorted(a.album.glob("*.record.json"))
    if not records:
        sys.exit(f"{a.album} has no file that ends in .record.json: run first-days render first")
    if not shutil.which("ffmpeg"):
        sys.exit("ffmpeg is not installed")
    a.out.mkdir(parents=True, exist_ok=True)
    lines = []
    for path in records:
        record = json.loads(path.read_text(encoding="utf-8"))
        track = {"genesis": 1, "clock": 2, "heartbeat": 3}[record["request"]["track"]]
        tags = {
            "title": record["title"],
            "artist": record["creator"],
            "album": "First days album",
            "track": str(track),
            "copyright": "CC BY 4.0",
            "comment": "https://github.com/chethandvg/first-days-album",
        }
        meta = [x for key, value in tags.items() for x in ("-metadata", f"{key}={value}")]
        for name in [path.name, *(f["path"] for f in record["files"])]:
            source = a.album / name
            if source.suffix != ".wav":
                shutil.copyfile(source, a.out / name)
                continue
            flac = a.out / f"{source.stem}.flac"
            ffmpeg("-i", str(source), "-compression_level", "8", *meta, str(flac))
            # Exactly what a listener is told to do; the WAV file on a pipe would have no length in its header.
            again = a.out / f"{source.stem}.again.wav"
            ffmpeg("-i", str(flac), *PLAIN, str(again))
            same = again.read_bytes() == source.read_bytes()
            again.unlink()
            if not same:
                sys.exit(f"{flac} does not give {source} again")
            lines.append(f"    ffmpeg -i {flac.name} {' '.join(PLAIN)} {name}")
            if not name.endswith("_events.wav"):  # the notes of Genesis alone are for programs
                ffmpeg("-i", str(source), "-c:a", "libmp3lame", "-q:a", "0", *meta, str(a.out / f"{source.stem}.mp3"))
        print(f"{record['title']}: packed", flush=True)
    version = json.loads(records[0].read_text(encoding="utf-8"))["software"]["version"]
    text = HOW_TO_CHECK.format(lines="\n".join(lines), version=version)
    (a.out / "HOW-TO-CHECK.txt").write_text(text, encoding="utf-8", newline="\n")
    sums = [
        f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}"
        for f in sorted(a.out.iterdir())
        if f.name != "SHA256SUMS.txt"
    ]
    (a.out / "SHA256SUMS.txt").write_text("\n".join(sums) + "\n", encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
