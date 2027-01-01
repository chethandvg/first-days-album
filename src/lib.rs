// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! # First days album
//!
//! An album about the first weeks of life, track by track. Each track is composed by a program from measured numbers, a seed and
//! written rules, and it comes with its sound, a manifest that says where every note comes from, and the pictures of its film.
//!
//! ```
//! use first_days_album::{Request, Track, compose, tracks};
//!
//! assert_eq!(tracks().len(), 3);
//! let piece = compose(&Request { version: 2, ..Request::new(Track::Clock) })?;
//! assert_eq!((piece.slug(), piece.seconds().round()), ("clock-2".to_owned(), 245.0));
//! // Its notes with their reasons, its film's movements, its captions, its sound:
//! println!("{} notes, {} movements", piece.events()?.len(), piece.pictures()?.len());
//! let mut stream = piece.stream()?;
//! let mut second = vec![0.0f32; 2 * 44_100];
//! stream.fill(&mut second)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! [`Piece::write_folder`] writes all files of a track, and [`check_folder`] makes them again and compares every byte.
//!
//! Nothing here is a recording, and nothing is claimed about an effect of the music on anybody.
//!
//! Part of [Frequencies of Life](https://chethandvg.github.io/frequencies-of-life/). The README lists the claims behind it.

mod album;
mod clock;
mod data;
mod files;
mod genesis;
mod heart;
mod manifest;
mod notes;
mod picture;
mod piece;
mod track;

pub use album::{Piece, Request, SAMPLE_RATE, compose};
pub use data::{ClockData, SEGMENT_COUNT};
#[doc(hidden)]
pub use files::Scratch;
pub use files::{
    FileRecord, GenesisFiles, Line, RECORD_SCHEMA, Record, Report, check_folder, genesis_files,
    sha256_hex,
};
/// What plays the score of a track: a band, a stream, and what a rendered file measures.
pub use functional_music_generators::{Ensemble, Measured, Rendered, Score, Stream};
pub use genesis::RELEASED;
pub use manifest::DataNote;
pub use picture::{CARD_S, Moment, SHORT_CARD_S};
pub use piece::{Label, Mark, Movement};
pub use track::{About, Track, VersionAbout, tracks};

use std::fmt;

/// The Rust examples of the README run with the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

/// Something that cannot be composed, played, drawn or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumError {
    name: String,
    message: String,
}

impl AlbumError {
    pub(crate) fn new(name: &str, requirement: impl fmt::Display, got: impl fmt::Display) -> Self {
        Self {
            name: name.to_owned(),
            message: format!("{name} must be {requirement}, got {got}"),
        }
    }

    pub(crate) fn other(name: &str, message: impl fmt::Display) -> Self {
        Self {
            name: name.to_owned(),
            message: format!("{name}: {message}"),
        }
    }

    /// What was wrong: the name of the number, the file or the step.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for AlbumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AlbumError {}

/// The errors of the libraries below keep their message.
macro_rules! from_errors {
    ($($error:ty => $name:literal),+ $(,)?) => {
        $(impl From<$error> for AlbumError {
            fn from(e: $error) -> Self {
                Self::other($name, e)
            }
        })+
    };
}
from_errors! {
    biological_harmony::HarmonyError => "composing",
    functional_music_generators::MusicError => "playing",
    fertilization_sonification::GenesisError => "Genesis",
    sonification_core::SonifyError => "the MIDI file",
}

/// The result type of this crate.
pub type Result<T> = std::result::Result<T, AlbumError>;

/// `x` if it lies between two bounds; NaN does not.
pub(crate) fn within(name: &str, x: f64, low: f64, high: f64) -> Result<f64> {
    if (low..=high).contains(&x) {
        Ok(x)
    } else {
        Err(AlbumError::new(name, format!("from {low} to {high}"), x))
    }
}

/// The package's version, as it stands in scores and manifests.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
