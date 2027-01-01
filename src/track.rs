// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The album's list: its tracks, their versions, and the words that stand beside them.

use crate::{AlbumError, Result, clock, heart};
use serde::Serialize;

/// A track of the album.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    /// Track 1: from the sperm to the heartbeat, in five minutes.
    Genesis,
    /// Track 2: the clock that counts out the segments of the spine.
    Clock,
    /// Track 3: the heart from the sixth to the tenth week.
    Heartbeat,
}

/// A track in words.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct About {
    /// The name by which it is asked for.
    pub name: Track,
    /// Its place on the album, from 1.
    pub number: u32,
    /// Its title.
    pub title: &'static str,
    /// The time that it is about.
    pub when: &'static str,
    /// What it is, in some sentences.
    pub about: &'static str,
    /// What to know before pressing Play, where there is something.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<&'static str>,
    /// One sentence for a title card, in a film and on the wall: what will be heard, so that nobody meets it unprepared.
    pub card: &'static str,
    /// Its versions. The first one is the one that the author chose by ear for the album; it plays when nothing is said.
    pub versions: &'static [VersionAbout],
    /// Whose data it rests on, in the short form for a film.
    pub credit: &'static str,
}

/// A version of a track in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VersionAbout {
    /// Its number, from 1.
    pub number: u32,
    /// The kind of music.
    pub name: &'static str,
    /// What it is like, in one sentence.
    pub about: &'static str,
}

const fn version(number: u32, name: &'static str, about: &'static str) -> VersionAbout {
    VersionAbout {
        number,
        name,
        about,
    }
}

static ABOUT: [About; 3] = [
    About {
        name: Track::Genesis,
        number: 1,
        title: "Genesis",
        when: "From fertilisation to week 10 of gestation",
        about: "Five minutes in four parts: the beat of sperm tails, the calcium spikes of a waking egg, the first divisions, and a heart. The tails beat at rates between two measured ones, and the divisions up to eight cells and the heart keep measured times. The waking egg follows a model; the times of 12 to 32 cells and a second, slower heartbeat are assumptions.",
        before: Some(
            "At 0:36, after near silence, chimes ring out suddenly: the loudest place of the piece. The last part, from 3:53 on, is the heartbeat of human embryos.",
        ),
        card: "The last part lets you hear the heartbeat of human embryos, made by a computer.",
        versions: &[version(
            1,
            "Released",
            "The piece as it was released in December 2026, to the byte.",
        )],
        credit: "Data: the sources in its manifest",
    },
    About {
        name: Track::Clock,
        number: 2,
        title: "Thirty-nine",
        when: "From about week 3 after fertilisation",
        about: "In the cells from which the spine will be made a clock ticks, and with every tick one more segment is cut off, from the head down. Each tick is two bars here, and with each one the pattern has one step more: 4 for the back of the head, 8 for the neck, 12 for the chest, 5, 5 and 5 for the rest, thirty-nine in all. From the neck to the sacrum the faster clock of the mouse runs beside it, and now and then the two meet.",
        before: None,
        card: "One more segment of the spine with every tick: count with it.",
        versions: &[
            version(
                1,
                "Ambient",
                "Glass, bells and a flute over long chords: wide and slow, with a long climb in the middle.",
            ),
            version(
                2,
                "Lo-fi",
                "An electric piano, a round bass and lazy drums, a little wobbly like an old tape.",
            ),
            version(
                3,
                "Electronic",
                "A straight beat, marimbas that fill up step by step, a bass between the strokes.",
            ),
        ],
        credit: "Data: Matsuda et al. 2020; O'Rahilly and Müller 2003",
    },
    About {
        name: Track::Heartbeat,
        number: 3,
        title: "First heartbeat",
        when: "Weeks 6 to 10 of gestation",
        about: "A slow piece through which a faster heart runs: the median heart rates of human embryos from the sixth to the tenth week of gestation, 117, 146, 174, 176 and 174 beats a minute, in real time.",
        before: Some(
            "This track is about the heartbeat of human embryos in weeks 6 to 10 of a pregnancy, and one is heard in it almost from the beginning to the end. If you would rather not hear that today, track 2 has none.",
        ),
        card: "You will hear the heartbeat of human embryos, made by a computer.",
        versions: &[
            version(
                1,
                "Calm",
                "Strings, a soft piano and a harp; the music keeps to the heart and quickens with it.",
            ),
            version(
                2,
                "Lo-fi",
                "A felt piano, a hummed tune and lazy drums that come in with the seventh week; their light, even strokes are the heart.",
            ),
            version(
                3,
                "Cinematic",
                "Wide strings that take minutes to grow; the beat stays slow while the heart runs faster in it.",
            ),
        ],
        credit: "Data: Ouyang et al. 2020",
    },
];

/// The tracks of the album in their order.
///
/// ```
/// use first_days_album::tracks;
///
/// let names: Vec<_> = tracks().iter().map(|t| (t.number, t.name.as_str(), t.versions.len())).collect();
/// assert_eq!(names, [(1, "genesis", 1), (2, "clock", 3), (3, "heartbeat", 3)]);
/// ```
pub fn tracks() -> &'static [About] {
    &ABOUT
}

impl Track {
    /// Its name: `genesis`, `clock` or `heartbeat`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Genesis => "genesis",
            Self::Clock => "clock",
            Self::Heartbeat => "heartbeat",
        }
    }

    /// The track with this name or number.
    ///
    /// ```
    /// use first_days_album::Track;
    ///
    /// assert_eq!(Track::from_name("2")?, Track::Clock);
    /// assert!(Track::from_name("4").is_err());
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn from_name(name: &str) -> Result<Self> {
        let found = ABOUT
            .iter()
            .find(|t| t.name.as_str() == name || t.number.to_string() == name);
        found.map(|t| t.name).ok_or_else(|| {
            AlbumError::new(
                "the track",
                "genesis, clock or heartbeat, or a number from 1 to 3",
                format!("{name:?}"),
            )
        })
    }

    /// The track in words.
    pub fn about(self) -> &'static About {
        &ABOUT[self as usize]
    }

    /// Its version with a number from 1, as an index.
    pub(crate) fn version(self, number: u32) -> Result<usize> {
        let many = self.about().versions.len();
        if number >= 1 && number as usize <= many {
            return Ok(number as usize - 1);
        }
        let wanted = if many == 1 {
            "1, its only one".to_owned()
        } else {
            format!("from 1 to {many}")
        };
        Err(AlbumError::new(
            &format!("the version of {}", self.as_str()),
            wanted,
            number,
        ))
    }

    /// The seed with which a version is composed when nothing else is said.
    pub(crate) fn seed(self, version: usize) -> u64 {
        match self {
            Self::Genesis => 0,
            Self::Clock => clock::VERSIONS[version].seed,
            Self::Heartbeat => heart::VERSIONS[version].seed,
        }
    }

    /// The gain in dB that brings the version, as it is composed when nothing else is said, to its loudness. It was
    /// found by functional-music-generators, which without it plays a score through once before it begins.
    pub(crate) fn gain_db(self, version: usize) -> Option<f64> {
        match self {
            Self::Genesis => None,
            Self::Clock => Some(clock::GAINS_DB[version]),
            Self::Heartbeat => Some(heart::GAINS_DB[version]),
        }
    }
}
