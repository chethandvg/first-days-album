# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
"""Render every version of tracks 2 and 3 in full, with a page that plays them side by side, to choose by ear.

    cargo build --release
    python scripts/listen.py FOLDER [--only clock-1 --only heartbeat-2]

The files are FLAC, made by ffmpeg, or WAV where it is not installed. Every version has the same loudness, so that
nobody chooses the louder one. Open FOLDER/index.html from the disk. Needs Python 3.10 or later and nothing else.
"""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folder", type=Path)
    ap.add_argument("--only", action="append", help="only this version, such as clock-1; may come more than once")
    a = ap.parse_args()
    command = shutil.which("first-days", path=str(HERE.parent / "target" / "release")) or shutil.which("first-days")
    if not command:
        sys.exit("there is no first-days: run cargo build --release first")
    listed = subprocess.run([command, "list", "--json"], capture_output=True, check=True).stdout
    tracks = [t for t in json.loads(listed) if len(t["versions"]) > 1]
    names = [f"{t['name']}-{v['number']}" for t in tracks for v in t["versions"]]
    unknown = set(a.only or []) - set(names)
    if unknown:
        sys.exit(f"there is no {', '.join(sorted(unknown))}; there are {', '.join(names)}")
    ffmpeg = shutil.which("ffmpeg")
    a.folder.mkdir(parents=True, exist_ok=True)
    for t in tracks:
        for v in t["versions"]:
            name = f"{t['name']}-{v['number']}"
            sound = a.folder / f"{name}.{'flac' if ffmpeg else 'wav'}"
            v["file"] = sound.name
            if not a.only or name in a.only:
                with tempfile.TemporaryDirectory(dir=a.folder) as made:
                    render = [command, "render", t["name"], "--version", str(v["number"]), "--out", made]
                    print(subprocess.run(render, check=True, capture_output=True, text=True).stdout.strip(), flush=True)
                    wav = Path(made) / f"{name}.wav"
                    if ffmpeg:
                        run = [ffmpeg, "-hide_banner", "-loglevel", "error", "-y", "-i", str(wav)]
                        run += ["-metadata", f"title={t['title']} ({v['name']})", "-metadata", "copyright=CC BY 4.0"]
                        run += ["-metadata", "artist=Chethan Dandebala Venkatarama", str(sound)]
                        subprocess.run(run, check=True)
                    else:
                        shutil.move(wav, sound)
            if not sound.exists():
                sys.exit(f"{sound} is not there yet: run once without --only")
    page = (HERE / "listen.html").read_text(encoding="utf-8")
    data = json.dumps(tracks, ensure_ascii=False).replace("</", "<\\/")
    (a.folder / "index.html").write_text(page.replace("/*TRACKS*/[]", data), encoding="utf-8", newline="\n")
    print(f"open {a.folder / 'index.html'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
