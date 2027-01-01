# First days album: Python bindings

Python bindings for [first-days-album](https://github.com/chethandvg/first-days-album), built from the Rust core with PyO3 and maturin: music about the first weeks of life, composed by a program from measured numbers, with a manifest that says where every note comes from. Nothing is a recording, and nothing is claimed about an effect on anybody.

```bash
pip install first-days-album
```

```python
import first_days_album as album

for track in album.tracks():
    print(track["number"], track["title"], [version["name"] for version in track["versions"]])

request = {"track": "clock", "version": 3}
record = album.write_folder(request, "the-clock")  # the sound, the manifest, the score, a MIDI file ...
print(record["measured"], album.check_folder("the-clock")["pass"])

stream = album.Stream(request)  # the same sound, a second at a time
second = stream.read(stream.sample_rate)  # a float32 array with one row a frame: left, right
```

A request is a dict or its JSON text. Only `track` is needed: `genesis`, `clock` or `heartbeat`, or its number. `version` goes from 1 to 3 (Genesis has one), `seed` gives another piece from the same data, and `data` other data for the clock: `{"human_period_h": 5.5, "mouse_period_h": [2, 3], "segments": 38}`.

Tracks 1 and 3 are about the heartbeat of human embryos; `tracks()` says so in `before`, and in `card` in one sentence for a title.

| Function | Gives |
|---|---|
| `tracks()` | every track: its title, words and versions |
| `compose(request)` | the length, the words, the movements, the moments that have words, the count of every moment, and a stretch for a short film |
| `data_notes(request, layer)` | the notes that carry data: `segments` or `mouse` for the clock, `heart` for the heartbeat |
| `events(request)` | every note in the order of time, each with why it is there |
| `score(request)`, `band(request)`, `midi(request)` | the notes as `score@1`, the instruments as `ensemble@1`, and a MIDI file as `bytes`; `None` for the score and the band of Genesis |
| `manifest(request)` | where every sound comes from, by the format of sonification-manifest 0.2; that of Genesis is written with its sound |
| `pictures(request)`, `picture(request, from_s, to_s, scene)` | the pictures for visuals-core, one for each movement or of a stretch. The scenes are `field`, `rings`, `cells` and `pulse` for Genesis, `ladder`, `orbit` and `rain` for the clock, `field`, `pulse` and `rain` for the heartbeat |
| `captions(request)` | the words as WebVTT |
| `write_folder(request, folder)`, `check_folder(folder)` | all files of a track and their record; and whether making them again gives the same bytes |
| `Stream(request)` | the sound of tracks 2 and 3: `read(frames)`, `skip(frames)`, `frames`, `position`, `sample_rate` |
| `fingerprint(request, from_s, to_s)` | the SHA-256 of a stretch as a WAV file, the same in Rust and JavaScript |

What cannot be composed raises `ValueError`, a value of a wrong type `TypeError`. Other threads run on while sound is made. Genesis is rendered as a whole and needs about 0.7 GB of memory.

Wheels are published for Linux (x86-64 and arm64, glibc 2.17 or later), macOS (Intel and Apple silicon) and Windows (x86-64), for CPython 3.10 or later. On any other platform or interpreter (PyPy, free-threaded CPython) pip builds the source package, which needs a Rust toolchain; those builds are not tested.

Code: PolyForm Noncommercial 1.0.0. Music, scores and manifests: CC BY 4.0, Chethan Dandebala Venkatarama.
