// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! What a track is before it sounds: its score, its band, its movements and the moments that have words.

use biological_harmony::{Part, Spec};
use functional_music_generators::Ensemble;
use serde::Serialize;
use std::collections::BTreeMap;

/// A moment that is said in words: the caption of the picture, and what the page tells about the sound.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mark {
    /// The second.
    pub t: f64,
    /// A few words for the picture.
    pub short: String,
    /// One or two sentences for whoever listens or reads.
    pub text: String,
    /// The measured number behind it, if there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The id of the claim that says how the number is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
}

impl Mark {
    pub(crate) fn new(t: f64, short: &str, text: &str) -> Self {
        Self {
            t,
            short: short.to_owned(),
            text: text.to_owned(),
            value: None,
            claim: None,
        }
    }
}

/// What stands in large letters from a second on, in the pictures and in the installation: the few words of a mark, and
/// between the marks the count of the moment, such as `Segment 17 of 39` or `Week 7: 141 beats a minute`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Label {
    /// The second.
    pub t: f64,
    /// The words.
    pub text: String,
}

/// Seconds for which the words of a mark stand before a count takes their place, and seconds that a count has before the
/// next mark; one that would have less is left out.
const READ_S: f64 = 4.0;
const SEEN_S: f64 = 2.0;

/// The marks' few words, and the counts where there is time for them.
pub(crate) fn labels(marks: &[Mark], counts: Vec<Label>) -> Vec<Label> {
    let mut labels: Vec<Label> = marks
        .iter()
        .map(|m| Label {
            t: m.t,
            text: m.short.clone(),
        })
        .collect();
    labels.extend(counts.into_iter().filter(|c| {
        let next = marks.partition_point(|m| m.t <= c.t);
        let read = next == 0 || c.t - marks[next - 1].t >= READ_S - 1e-9;
        read && marks.get(next).is_none_or(|m| m.t - c.t >= SEEN_S)
    }));
    labels.sort_by(|a, b| a.t.total_cmp(&b.t));
    labels
}

/// A stretch of a track with a picture of its own.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Movement {
    /// Its name.
    pub name: String,
    /// The scene of visuals-core that shows it.
    pub scene: &'static str,
    /// Its first second.
    pub start_s: f64,
    /// The second at which the next one begins, or the end.
    pub end_s: f64,
    /// How to read the picture, and what is heard.
    pub reading: String,
}

impl Movement {
    pub(crate) fn new(
        name: &str,
        scene: &'static str,
        start_s: f64,
        end_s: f64,
        reading: &str,
    ) -> Self {
        Self {
            name: name.to_owned(),
            scene,
            start_s,
            end_s,
            reading: reading.to_owned(),
        }
    }
}

/// What is known about a note that carries data, beside the note itself.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Told {
    pub(crate) part: &'static str,
    pub(crate) beat: f64,
    /// Where it stands in the data's own time: hours for the clocks, seconds for the heart.
    pub(crate) at: f64,
    pub(crate) values: Vec<(&'static str, f64)>,
    /// The id of its source in the manifest.
    pub(crate) source: &'static str,
}

/// Something measured on which a track rests, for the sources of its manifest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Fact {
    /// A record or a function of the dataset, and its id in the manifest.
    Measured(&'static str, &'static str),
    /// The number of segments.
    Segments,
    /// The five weekly medians.
    Hearts,
}

/// A composed track before it is put together: what the arrangement gives.
pub(crate) struct Draft {
    /// Each tempo from its beat on, in beats a minute.
    pub(crate) tempo: Vec<(f64, f64)>,
    pub(crate) length_beats: f64,
    pub(crate) parts: Vec<Part>,
    pub(crate) spec: Spec,
    /// The version of the composer.
    pub(crate) composer: String,
    pub(crate) band: Ensemble,
    pub(crate) told: Vec<Told>,
    pub(crate) marks: Vec<Mark>,
    /// What is counted between the marks.
    pub(crate) counts: Vec<Label>,
    pub(crate) movements: Vec<Movement>,
    pub(crate) facts: Vec<Fact>,
    /// The sources behind the notes of each part, by their ids in the manifest.
    pub(crate) behind: BTreeMap<String, Vec<&'static str>>,
    /// The track in words, where the usual ones are not true of it.
    pub(crate) about: Option<String>,
    /// How many times faster than life.
    pub(crate) factor: f64,
}

/// The height at `x` of a line through points; before the first and after the last it is level.
pub(crate) fn along(x: f64, points: &[(f64, f64)]) -> f64 {
    let after = points.partition_point(|p| p.0 <= x);
    match (after.checked_sub(1).map(|i| points[i]), points.get(after)) {
        (Some((a, low)), Some(&(b, high))) => low + (high - low) * (x - a) / (b - a),
        (Some((_, y)), None) => y,
        (None, Some(&(_, y))) => y,
        (None, None) => 0.0,
    }
}
