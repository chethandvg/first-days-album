# Golden vectors

Each `*.json` file here is a list of input/output cases that the Rust crate, the Python bindings and the WebAssembly bindings must all reproduce. The format is `golden-vectors@1` from [evidence-kernel](https://github.com/chethandvg/evidence-kernel).

| File | What it holds |
|---|---|
| `clocks.json` | every segment and every tick of the mouse's clock in the three versions of track 2, and once with other data: second, hours, pitch, place, numbers |
| `heart.json` | every beat of the heart in the three versions of track 3: second, rate, age |

[`generate.py`](generate.py) works them out and never runs the package: the clocks in exact fractions, the heart with 40 digits, from the measured numbers, typed in from their sources, and the mapping as the documentation states it. `python vectors/generate.py` writes the files, with `--check` it says whether they are up to date.
