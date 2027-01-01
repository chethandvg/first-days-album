// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Python bindings for `first-days-album`. Every function keeps the Rust name; the methods of `Piece` become functions of a
//! request (`Piece::score` is `score`), and `Piece::stream` is the class `Stream`. A request is a dict or its JSON text; what
//! comes back are plain dicts and lists, files are `bytes`, and sound is a float32 numpy array with one row a frame. What
//! cannot be played raises `ValueError`, a value of a wrong type `TypeError`.

use pyo3::prelude::*;

/// An album about the first weeks of life, composed by a program from measured numbers.
///
/// >>> import first_days_album as album
/// >>> album.write_folder({"track": "clock", "version": 2}, "the-clock")
///
/// tracks() lists the tracks and their versions. A request is a dict (or its JSON text) with "track" (genesis, clock or
/// heartbeat) and, if wanted, "version", "seed" and, for the clock, "data". Nothing is a recording, and nothing is claimed
/// about an effect on anybody.
#[pymodule]
mod first_days_album {
    use first_days_album_rs as imp;
    use numpy::{IntoPyArray, PyArray2, PyArrayMethods};
    use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
    use pyo3::prelude::*;
    use pyo3::types::{PyBool, PyBytes, PyDict, PyString};
    use serde::Serialize;
    use std::path::PathBuf;

    fn ok<T>(r: imp::Result<T>) -> PyResult<T> {
        r.map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// A request from a dict or from JSON text.
    fn request_of(value: &Bound<'_, PyAny>) -> PyResult<imp::Request> {
        let text: String = if let Ok(text) = value.cast::<PyString>() {
            text.to_str()?.to_owned()
        } else {
            let py = value.py();
            let kwargs = PyDict::new(py);
            // NaN and infinity are no JSON; without this they would be written all the same.
            kwargs.set_item("allow_nan", false)?;
            py.import("json")?
                .call_method("dumps", (value,), Some(&kwargs))?
                .extract()?
        };
        ok(imp::Request::from_json(&text))
    }

    fn piece_of(value: &Bound<'_, PyAny>) -> PyResult<imp::Piece> {
        ok(imp::compose(&request_of(value)?))
    }

    /// A Rust value as plain dicts and lists, through Python's `json`.
    fn to_py<'py>(py: Python<'py>, value: &impl Serialize) -> PyResult<Bound<'py, PyAny>> {
        let text =
            serde_json::to_string(value).map_err(|e| PyValueError::new_err(e.to_string()))?;
        py.import("json")?.call_method1("loads", (text,))
    }

    /// A whole number of frames. `True` is none.
    fn frames_of(value: &Bound<'_, PyAny>) -> PyResult<u64> {
        let py = value.py();
        match value.extract() {
            Ok(frames) if !value.is_instance_of::<PyBool>() => Ok(frames),
            Err(e) if e.is_instance_of::<PyOverflowError>(py) => {
                Err(PyValueError::new_err(format!(
                    "frames must be a whole number from 0 to {}, got {value}",
                    u64::MAX
                )))
            }
            _ => Err(PyTypeError::new_err(format!(
                "frames must be a whole number, not {}",
                value.get_type().name()?
            ))),
        }
    }

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add("__version__", env!("CARGO_PKG_VERSION"))?;
        m.add("SAMPLE_RATE", imp::SAMPLE_RATE)
    }

    /// The tracks of the album: their titles, words and versions.
    #[pyfunction]
    fn tracks(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        to_py(py, &imp::tracks())
    }

    /// A track without its notes and its sound: its length, words, movements, the moments that have words, and in "labels" the
    /// count of every moment.
    #[pyfunction]
    fn compose<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &piece_of(request)?.summary())
    }

    /// The notes as a score@1 dict; None for Genesis, whose notes are in its manifest.
    #[pyfunction]
    fn score<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &piece_of(request)?.score())
    }

    /// The band as an ensemble@1 dict of functional-music-generators; None for Genesis.
    #[pyfunction]
    fn band<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &piece_of(request)?.band())
    }

    /// Every note in the order of time, with its part, its pitch, and in "why" and "claim" where it comes from.
    #[pyfunction]
    fn events<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &ok(piece_of(request)?.events())?)
    }

    /// The notes that carry data, by their layer: "segments" or "mouse" for the clock, "heart" for the heartbeat.
    #[pyfunction]
    fn data_notes<'py>(request: &Bound<'py, PyAny>, layer: &str) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &ok(piece_of(request)?.data_notes(layer))?)
    }

    /// The picture of every movement, as visuals-piece@1 dicts; second 0 of each is the beginning of its movement.
    #[pyfunction]
    fn pictures<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &ok(piece_of(request)?.pictures())?)
    }

    /// The picture of a stretch in a scene of visuals-core, as a visuals-piece@1 dict whose second 0 is `from_s`. The scenes are
    /// field, rings, cells and pulse for Genesis, ladder, orbit and rain for the clock, field, pulse and rain for the heartbeat.
    #[pyfunction]
    fn picture<'py>(
        request: &Bound<'py, PyAny>,
        from_s: f64,
        to_s: f64,
        scene: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        to_py(
            request.py(),
            &ok(piece_of(request)?.picture(from_s, to_s, scene))?,
        )
    }

    /// The moments with words as a caption track (WebVTT).
    #[pyfunction]
    fn captions(request: &Bound<'_, PyAny>) -> PyResult<String> {
        Ok(piece_of(request)?.captions())
    }

    /// Where every sound comes from, as a sonification-manifest/0.2 dict without a file. That of Genesis is written together
    /// with its sound, by `write_folder`.
    #[pyfunction]
    fn manifest<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        to_py(request.py(), &ok(piece_of(request)?.manifest(None))?)
    }

    /// The notes as a standard MIDI file. For Genesis the piece is rendered for it.
    #[pyfunction]
    fn midi<'py>(request: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
        let piece = piece_of(request)?;
        let bytes = request.py().detach(|| piece.midi());
        Ok(PyBytes::new(request.py(), &ok(bytes)?))
    }

    /// The SHA-256 of the WAV file of a stretch: the same in Rust, Python and JavaScript.
    #[pyfunction]
    fn fingerprint(request: &Bound<'_, PyAny>, from_s: f64, to_s: f64) -> PyResult<String> {
        let piece = piece_of(request)?;
        ok(request.py().detach(|| piece.fingerprint(from_s, to_s)))
    }

    /// Writes every file of a track into a folder: the sound, the manifest, the score, the band, a MIDI file, the captions and
    /// the record, which comes back as a dict.
    #[pyfunction]
    fn write_folder<'py>(
        request: &Bound<'py, PyAny>,
        folder: PathBuf,
    ) -> PyResult<Bound<'py, PyAny>> {
        let piece = piece_of(request)?;
        let record = request.py().detach(|| piece.write_folder(&folder, |_| {}));
        to_py(request.py(), &ok(record)?)
    }

    /// Makes the files of a folder again and compares every byte: {"pass": ..., "lines": [{"what": ..., "ok": ...}]}.
    #[pyfunction]
    fn check_folder(py: Python<'_>, folder: PathBuf) -> PyResult<Bound<'_, PyAny>> {
        let report = py.detach(|| imp::check_folder(&folder));
        to_py(py, &ok(report)?)
    }

    /// The sound of track 2 or 3, made while it plays; Genesis is rendered as a whole and has none.
    ///
    /// >>> stream = Stream({"track": "heartbeat"})
    /// >>> stream.read(44100).shape
    /// (44100, 2)
    #[pyclass]
    struct Stream(imp::Stream);

    #[pymethods]
    impl Stream {
        #[new]
        fn new(request: &Bound<'_, PyAny>) -> PyResult<Self> {
            let piece = piece_of(request)?;
            Ok(Self(ok(request.py().detach(|| piece.stream()))?))
        }

        /// The next frames as a float32 array with one row a frame, left and right; fewer at the end, and none after it.
        fn read<'py>(
            &mut self,
            py: Python<'py>,
            frames: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyArray2<f32>>> {
            // No more than are left are made room for.
            let left = self.0.frames() - self.0.position();
            let mut block = vec![0.0f32; 2 * frames_of(frames)?.min(left) as usize];
            let stream = &mut self.0;
            let n = py
                .detach(|| stream.fill(&mut block))
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            block.truncate(2 * n);
            block.into_pyarray(py).reshape([n, 2])
        }

        /// Goes on by so many frames without giving them, which takes as long as making them.
        fn skip(&mut self, py: Python<'_>, frames: &Bound<'_, PyAny>) -> PyResult<()> {
            let frames = frames_of(frames)?;
            let stream = &mut self.0;
            py.detach(|| stream.skip(frames))
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }

        /// The frames of the whole track.
        #[getter]
        fn frames(&self) -> u64 {
            self.0.frames()
        }

        /// The frames that were given or skipped.
        #[getter]
        fn position(&self) -> u64 {
            self.0.position()
        }

        /// The frames a second.
        #[getter]
        fn sample_rate(&self) -> u32 {
            self.0.sample_rate()
        }
    }
}
