// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! What is asked for, and the piece that comes of it: its notes, its band, its movements, its words.

use crate::data::ClockData;
use crate::piece::{Draft, Fact, Label, Mark, Movement, Told, labels};
use crate::track::Track;
use crate::{AlbumError, Result, VERSION, clock, genesis, heart};
use biological_harmony::{Genre, MAX_SEED, MadeBy, Meter, SCORE_SCHEMA, Score, Spec, Tempo};
use functional_music_generators::{Ensemble, Stream};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The frames a second of every track.
pub const SAMPLE_RATE: u32 = 44_100;

/// Which piece: a track, one of its versions and, for whoever wants another piece, a seed and other data.
///
/// ```
/// use first_days_album::{Request, Track, compose};
///
/// let request = Request::from_json(r#"{"track": "clock", "version": 2}"#)?;
/// assert_eq!(request, Request { version: 2, ..Request::new(Track::Clock) });
/// // Another period is another piece: a slower clock makes slower music.
/// let slow = r#"{"track": "clock", "data": {"human_period_h": 6, "mouse_period_h": [2, 3], "segments": 39}}"#;
/// let slow = compose(&Request::from_json(slow)?)?;
/// assert_eq!(slow.score().unwrap().tempo[0].bpm, 60.0); // 72 with the measured five hours
/// # Ok::<(), first_days_album::AlbumError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Request {
    /// The track.
    pub track: Track,
    /// The version, from 1.
    pub version: u32,
    /// The seed of the composed parts; the version's own when it is left out. Genesis has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Other data than the measured ones, for the clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ClockData>,
}

impl Request {
    /// The first version of a track, as the album plays it.
    pub fn new(track: Track) -> Self {
        Self {
            track,
            version: 1,
            seed: None,
            data: None,
        }
    }

    /// Reads a request from a JSON object; `track` is needed, and a field that does not belong is an error.
    pub fn from_json(text: &str) -> Result<Self> {
        let wrong = |what: &str| AlbumError::other("the request", what);
        let value: Value =
            serde_json::from_str(text).map_err(|e| AlbumError::other("the request", e))?;
        let Value::Object(mut fields) = value else {
            return Err(wrong(
                "it must be a JSON object, such as {\"track\": \"clock\", \"version\": 1}",
            ));
        };
        let track = match fields.remove("track") {
            Some(Value::String(name)) => Track::from_name(&name)?,
            Some(Value::Number(n)) => Track::from_name(&n.to_string())?,
            _ => return Err(wrong("it needs a track: genesis, clock or heartbeat")),
        };
        let mut whole = |name: &str, most: u64| match fields.remove(name) {
            None => Ok(None),
            // 1.0 is what JavaScript and some JSON writers make of 1.
            Some(v) => match v.as_f64() {
                Some(x) if x >= 0.0 && x <= most as f64 && x.fract() == 0.0 => {
                    Ok(Some(v.as_u64().unwrap_or(x as u64)))
                }
                _ => Err(AlbumError::new(
                    name,
                    format!("a whole number from 0 to {most}"),
                    v,
                )),
            },
        };
        let version = whole("version", u64::from(u32::MAX))?.unwrap_or(1) as u32;
        let seed = whole("seed", MAX_SEED)?;
        let data = fields
            .remove("data")
            .map(|d| ClockData::from_json(&d.to_string()))
            .transpose()?;
        if let Some(name) = fields.keys().next() {
            return Err(wrong(&format!(
                "there is no field {name:?}; there are track, version, seed and data"
            )));
        }
        let request = Self {
            track,
            version,
            seed,
            data,
        };
        request.check()?;
        Ok(request)
    }

    /// Whether there is such a piece.
    pub fn check(&self) -> Result<usize> {
        let version = self.track.version(self.version)?;
        if self.track == Track::Genesis && self.seed.is_some() {
            return Err(AlbumError::other(
                "seed",
                "Genesis is the released piece and takes no other seed",
            ));
        }
        if self.seed.is_some_and(|s| s > MAX_SEED) {
            return Err(AlbumError::new(
                "seed",
                format!("at most {MAX_SEED}"),
                self.seed.unwrap_or(0),
            ));
        }
        if let Some(data) = &self.data {
            if self.track != Track::Clock {
                let what = "only the clock takes other data: the others read the dataset as it is";
                return Err(AlbumError::other("data", what));
            }
            data.check()?;
        }
        Ok(version)
    }
}

/// A track that is composed and can be played, drawn and read.
#[derive(Debug, Clone)]
pub struct Piece {
    request: Request,
    title: String,
    seconds: f64,
    movements: Vec<Movement>,
    marks: Vec<Mark>,
    labels: Vec<Label>,
    pub(crate) music: Music,
}

/// Where the sound of a piece comes from.
#[derive(Debug, Clone)]
pub(crate) enum Music {
    /// The released piece, which its own package renders.
    Released(Box<fertilization_sonification::Piece>),
    /// A score and the band that plays it.
    Composed(Box<Composition>),
}

/// What tracks 2 and 3 are made of.
#[derive(Debug, Clone)]
pub(crate) struct Composition {
    pub(crate) score: Score,
    pub(crate) band: Ensemble,
    pub(crate) seed: u64,
    pub(crate) spec: Spec,
    pub(crate) composer: String,
    pub(crate) data: Option<ClockData>,
    pub(crate) told: Vec<Told>,
    pub(crate) facts: Vec<Fact>,
    pub(crate) behind: BTreeMap<String, Vec<&'static str>>,
    pub(crate) about: Option<String>,
    pub(crate) factor: f64,
}

impl Composition {
    /// Whether the numbers are the measured ones, and not somebody's own.
    pub(crate) fn is_measured(&self) -> bool {
        self.data.is_none_or(|d| d.is_measured())
    }
}

/// Composes a track. That takes some milliseconds and makes no sound.
///
/// ```
/// use first_days_album::{Request, Track, compose};
///
/// let piece = compose(&Request::new(Track::Clock))?;
/// assert_eq!((piece.title(), piece.movements().len()), ("Thirty-nine", 5));
/// println!("{}", piece.in_words());
/// # Ok::<(), first_days_album::AlbumError>(())
/// ```
pub fn compose(request: &Request) -> Result<Piece> {
    let version = request.check()?;
    let about = request.track.about();
    let seed = request.seed.unwrap_or(request.track.seed(version));
    let data = match (request.track, request.data) {
        (Track::Clock, None) => Some(ClockData::measured()?),
        (_, data) => data,
    };
    let draft = match request.track {
        Track::Genesis => {
            let piece = genesis::released()?;
            let marks = genesis::marks(&piece)?;
            return Ok(Piece {
                request: *request,
                title: about.title.to_owned(),
                seconds: genesis::seconds(&piece)?,
                movements: genesis::movements(&piece)?,
                labels: labels(&marks, Vec::new()),
                marks,
                music: Music::Released(Box::new(piece)),
            });
        }
        Track::Clock => clock::compose(version, data.unwrap_or(ClockData::measured()?), seed)?,
        Track::Heartbeat => heart::compose(version, seed)?,
    };
    let Draft {
        tempo,
        length_beats,
        parts,
        spec,
        composer,
        band,
        told,
        marks,
        counts,
        movements,
        facts,
        behind,
        about: words,
        factor,
    } = draft;
    let mut settings = Map::new();
    settings.insert("request".into(), json!(request));
    settings.insert("faster_than_life".into(), json!(factor));
    settings.insert("data".into(), json!(data));
    settings.insert(
        "composer".into(),
        json!({ "name": "biological-harmony", "version": composer, "spec": spec }),
    );
    let score = Score {
        schema: SCORE_SCHEMA.to_owned(),
        title: format!("{}, version {}", about.title, request.version),
        tempo: tempo
            .into_iter()
            .map(|(beat, bpm)| Tempo { beat, bpm })
            .collect(),
        meter: vec![Meter {
            beat: 0.0,
            beats: 4,
            unit: 4,
        }],
        length_beats,
        parts,
        made_by: MadeBy {
            software: env!("CARGO_PKG_NAME").to_owned(),
            version: VERSION.to_owned(),
            seed: Some(seed),
            settings: Some(settings),
        },
    };
    // The gain is known for the pieces as the album has them; for any other it is found before it plays.
    let usual = request
        .seed
        .is_none_or(|s| s == request.track.seed(version))
        && data.is_none_or(|d| d.is_measured());
    let gain_db = request.track.gain_db(version).filter(|_| usual);
    let band = Ensemble { gain_db, ..band };
    Ok(Piece {
        request: *request,
        title: about.title.to_owned(),
        seconds: score.duration_s()? + band.tail_s,
        movements,
        labels: labels(&marks, counts),
        marks,
        music: Music::Composed(Box::new(Composition {
            score,
            band,
            seed,
            spec,
            composer,
            data,
            told,
            facts,
            behind,
            about: words,
            factor,
        })),
    })
}

impl Piece {
    /// What was asked for.
    pub fn request(&self) -> &Request {
        &self.request
    }

    /// The track.
    pub fn track(&self) -> Track {
        self.request.track
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The length in seconds, with what rings out.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// The name of its files, such as `clock-2`; `genesis` for the first track, whose files keep their names.
    pub fn slug(&self) -> String {
        match self.request.track {
            Track::Genesis => "genesis".to_owned(),
            track => format!("{}-{}", track.as_str(), self.request.version),
        }
    }

    /// The movements, each with the scene that shows it.
    pub fn movements(&self) -> &[Movement] {
        &self.movements
    }

    /// The moments that are said in words, in their order.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// What stands in large letters from second to second: the few words of each mark, and between the marks the count of the
    /// moment, the segment or the rate of the heart.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// let piece = compose(&Request::new(Track::Clock))?;
    /// assert_eq!(piece.labels()[1].text, "Segment 2 of 39");
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn labels(&self) -> &[Label] {
        &self.labels
    }

    /// The notes, as a `score@1`. Genesis has none: its notes are in its manifest.
    pub fn score(&self) -> Option<&Score> {
        self.composition().map(|c| &c.score)
    }

    /// The band, as an `ensemble@1` of functional-music-generators, for the tracks that have a score.
    pub fn band(&self) -> Option<&Ensemble> {
        self.composition().map(|c| &c.band)
    }

    /// How many times faster than life the data run: 1 for the heart; `None` for Genesis, where it changes.
    pub fn faster_than_life(&self) -> Option<f64> {
        self.composition().map(|c| c.factor)
    }

    pub(crate) fn composition(&self) -> Option<&Composition> {
        match &self.music {
            Music::Released(_) => None,
            Music::Composed(c) => Some(c),
        }
    }

    /// The sound of track 2 or 3 as a stream, made block by block while it plays. Genesis cannot be made
    /// piece by piece: [`Piece::render`] gives it as a whole.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// let mut stream = compose(&Request::new(Track::Heartbeat))?.stream()?;
    /// let mut second = vec![0.0f32; 2 * 44_100]; // left, right, left, right ...
    /// assert_eq!(stream.fill(&mut second)?, 44_100);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn stream(&self) -> Result<Stream> {
        let c = self.composition().ok_or_else(|| {
            AlbumError::other(
                "Genesis",
                "it is rendered as a whole and cannot be streamed",
            )
        })?;
        Ok(Stream::of_score(&c.score, &c.band, c.seed, SAMPLE_RATE)?)
    }

    /// The piece in words, for people who cannot hear it.
    pub fn in_words(&self) -> String {
        let about = self.request.track.about();
        // Whole seconds that are over, as in every time that is shown.
        let (minutes, seconds) = minutes_of(self.seconds);
        let own = self.composition().and_then(|c| c.about.as_deref());
        let mut text = format!(
            "{} It lasts {minutes} minutes and {seconds} seconds.",
            own.unwrap_or(about.about),
        );
        if about.versions.len() > 1 {
            let v = &about.versions[self.request.version as usize - 1];
            text.push_str(&format!(
                " Version {}, {}: {}",
                v.number,
                v.name.to_lowercase(),
                v.about
            ));
        }
        if let Some(c) = self.composition() {
            let bpm = || c.score.tempo.iter().map(|t| t.bpm);
            let (first, last) = (
                bpm().next().unwrap_or(0.0),
                bpm().next_back().unwrap_or(0.0),
            );
            let (low, high) = (bpm().fold(first, f64::min), bpm().fold(first, f64::max));
            text.push_str(&if high - low < 1.0 {
                format!(
                    " The music goes at about {:.0} beats a minute.",
                    0.5 * (low + high)
                )
            } else {
                // Only a tempo that follows the heart changes, and it is quickest shortly before the end.
                format!(
                    " The music begins at about {:.0} beats a minute, rises to {:.0} and ends at {:.0}.",
                    first.round(),
                    high.round(),
                    last.round()
                )
            });
        }
        for m in &self.movements {
            text.push_str(&format!(
                " From {} on, {}.",
                clock_time(m.start_s),
                first_small(&m.name)
            ));
        }
        text
    }

    /// Everything about the piece but its notes and its sound, as one JSON object: what the page shows, and what `compose`
    /// gives in Python and JavaScript.
    pub fn summary(&self) -> Value {
        let about = self.request.track.about();
        json!({
            "request": self.request,
            "slug": self.slug(),
            "title": self.title,
            "number": about.number,
            "seconds": self.seconds,
            "faster_than_life": self.faster_than_life(),
            "before": about.before,
            "words": self.in_words(),
            "movements": self.movements,
            "marks": self.marks,
            "labels": self.labels,
            "moment": self.moment(),
        })
    }

    /// The genre in which the composer wrote, for a manifest.
    pub(crate) fn genre(&self) -> Option<Genre> {
        self.composition().map(|c| c.spec.genre)
    }
}

/// The minutes and the seconds that are over: 3 and 5 for 185.9.
fn minutes_of(seconds: f64) -> (u32, u32) {
    let whole = seconds as u32;
    (whole / 60, whole % 60)
}

/// `3:05` for 185 seconds.
pub(crate) fn clock_time(seconds: f64) -> String {
    let (minutes, seconds) = minutes_of(seconds);
    format!("{minutes}:{seconds:02}")
}

/// The name of a movement inside a sentence.
fn first_small(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        // Roman numbers and the like stay as they are.
        Some(c) if letters.clone().next().is_some_and(char::is_lowercase) => {
            c.to_lowercase().chain(letters).collect()
        }
        _ => name.to_owned(),
    }
}
