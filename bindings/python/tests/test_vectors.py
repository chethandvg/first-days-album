# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
"""The shared golden vectors and fingerprints, checked against the Python bindings, and what is Python's own."""

import json
import math
from pathlib import Path

import first_days_album as album
import numpy as np
import pytest
from evidence_kernel.vectors import check_dir

ROOT = Path(__file__).resolve().parents[3]
COMPOSED = [{"track": t, "version": v} for t in ("clock", "heartbeat") for v in (1, 2, 3)]


def test_golden_vectors():
    assert check_dir(ROOT / "vectors", album) > 0


def test_the_sound_is_the_same_as_in_rust():
    sounds = json.loads((ROOT / "tests/fixtures/fingerprints.json").read_text(encoding="utf-8"))["sounds"]
    assert len(sounds) == 8
    for s in sounds:
        assert album.fingerprint(s["request"], *s["stretch_s"]) == s["sha256"], s["request"]


@pytest.mark.parametrize("request_", COMPOSED, ids=lambda r: f"{r['track']}-{r['version']}")
def test_every_manifest_is_valid(request_):
    manifests = pytest.importorskip("sonification_manifest")
    report = manifests.validate(album.manifest(request_))
    assert report.valid and not report.warnings, [str(p) for p in report.problems]
    # The notes of the manifest are those that carry data, and it says the same of them as the package.
    layers = {layer["id"]: layer for layer in report.manifest["layers"]}
    for name in ("segments", "mouse") if request_["track"] == "clock" else ("heart",):
        notes = album.data_notes(request_, name)
        assert [e["audio_s"] for e in layers[name]["events"]] == [n["t"] for n in notes]


@pytest.mark.parametrize("data", [(5.5, [2, 3], 38), (3, [1, 8], 48), (8, [8, 8], 35)])
def test_the_manifest_with_other_numbers_is_valid_and_calls_them_unstated(data):
    manifests = pytest.importorskip("sonification_manifest")
    data = dict(zip(("human_period_h", "mouse_period_h", "segments"), data, strict=True))
    report = manifests.validate(album.manifest({"track": "clock", "data": data}))
    # The only thing to say against it is what is so: nobody knows where the three numbers come from.
    assert report.valid and [p.code for p in report.problems] == ["SM301"] * 3, [str(p) for p in report.problems]


def test_a_folder_is_written_and_checked(tmp_path):
    request = {"track": "clock", "version": 3}
    record = album.write_folder(request, tmp_path)
    names = sorted(p.name for p in tmp_path.iterdir())
    assert names == sorted([*(f["path"] for f in record["files"]), "clock-3.record.json"])
    assert abs(record["measured"]["integrated_lufs"] + 20) < 0.1
    report = album.check_folder(tmp_path)
    assert report["pass"], [x for x in report["lines"] if not x["ok"]]
    # One bit of the sound is another file.
    wav = tmp_path / "clock-3.wav"
    data = bytearray(wav.read_bytes())
    data[5000] ^= 1
    wav.write_bytes(data)
    report = album.check_folder(tmp_path)
    assert not report["pass"] and any("clock-3.wav" in x["what"] and not x["ok"] for x in report["lines"])


def test_a_stream_is_read():
    stream = album.Stream({"track": "heartbeat"})
    assert (stream.sample_rate, stream.position) == (album.SAMPLE_RATE, 0)
    first = stream.read(44100)
    assert first.shape == (44100, 2) and first.dtype == np.float32 and np.abs(first).max() > 0.01
    stream.skip(stream.frames - stream.position - 10)
    assert stream.read(10**15).shape == (10, 2)
    assert stream.read(5).shape == (0, 2)
    for call in (stream.read, stream.skip):
        for bad in (-1, 10**30):
            with pytest.raises(ValueError, match=f"^frames must be a whole number from 0 to .*, got {bad}$"):
                call(bad)
        for bad, name in ((1.5, "float"), ("3", "str"), (True, "bool"), (None, "NoneType")):
            with pytest.raises(TypeError, match=f"^frames must be a whole number, not {name}$"):
                call(bad)


def test_the_tracks_as_data():
    assert [t["name"] for t in album.tracks()] == ["genesis", "clock", "heartbeat"]
    piece = album.compose('{"track": "clock"}')
    assert piece == album.compose({"track": 2, "version": 1}) | {"request": piece["request"]}
    assert album.score({"track": "genesis"}) is None
    assert album.midi({"track": "clock"})[:4] == b"MThd"
    assert album.captions({"track": "genesis"}).startswith("WEBVTT")
    assert len(album.pictures({"track": "clock"})) == 5


@pytest.mark.parametrize(
    "bad",
    [
        {},
        {"track": "drums"},
        {"track": "clock", "version": 0},
        {"track": "clock", "seed": -1},
        {"track": "clock", "seed": math.nan},
        {"track": "clock", "colour": 1},
        {"track": "clock", "data": {"human_period_h": math.inf, "mouse_period_h": [2, 3], "segments": 39}},
        "not json",
        [1],
    ],
)
def test_what_cannot_be_played_is_an_error(bad):
    with pytest.raises(ValueError):
        album.compose(bad)


def test_wrong_types_and_stretches():
    with pytest.raises(TypeError):
        album.compose({"track": object()})
    with pytest.raises(ValueError):
        album.Stream({"track": "genesis"})
    with pytest.raises(ValueError):
        album.picture({"track": "clock"}, 5, math.nan, "rain")
    for scene in ("nonsense", "", "cells"):
        with pytest.raises(ValueError, match="ladder, orbit, rain"):
            album.picture({"track": "clock"}, 0, 10, scene)
    with pytest.raises(ValueError):
        album.check_folder("a folder that is not there")
