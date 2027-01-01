# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25

### Added

- Three tracks. `genesis` is the piece that fertilization-sonification released, to the byte. `clock` and `heartbeat` are new, each in three versions: ambient, lo-fi and electronic; calm, lo-fi and cinematic.
- `compose`: a track from its request (track, version, seed, other data for the clock) as a score, a band, pictures, captions, marks, the count of every moment, and a manifest of the format 0.2, in which every note that carries data names its claim. Numbers of one's own name none.
- `write_folder` and `check_folder`: all files of a track with a record of their hashes, and a check that makes them again and compares each byte.
- The command `first-days` with `list`, `render`, `check`, `film` and `short`. A film and a short come with their captions, and the title card of every one in which a heartbeat is heard says so.
- Python and WebAssembly bindings with the same functions and the same samples.
- A page in `web/` that makes the sound on the listener's device, tells where each note comes from, opens without a network, and runs by itself as an installation (`docs/installation.md`).
- A page for every track in `docs/tracks/`: what is heard minute by minute, what is measured and what is composed.
- `scripts/listen.py`: the six versions side by side, to choose by ear.
- Proofs in Lean 4 of when the two clocks meet, and that a tempo which follows the data keeps the data's own time.
