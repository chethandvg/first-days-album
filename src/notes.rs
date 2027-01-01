// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! What the arrangements of tracks 2 and 3 have in common. The chords, tunes, basses and drums are
//! biological-harmony's; here they are read by part, moved, thinned and given to other players. Every note keeps
//! the composer's reason and adds what was done to it.

use crate::Result;
use crate::data::sources_of;
use biological_harmony::{Drum, Note, Part, Role, Score, Spec, compose};
use functional_music_generators::{Player, Voice};
use libm::log2;
use std::collections::BTreeMap;

/// A part of an arrangement while it is written.
pub(crate) type Written = (&'static str, Role, Vec<Note>);

/// A millionth: so exactly beats, pitches and strengths are written down.
pub(crate) fn rounded(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

/// A number as it is said, with at most so many decimals: `2.5`, `3`.
pub(crate) fn tidy(x: f64, decimals: usize) -> String {
    let text = format!("{x:.decimals$}");
    if !text.contains('.') {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Whether a beat lies from one beat on and before another.
pub(crate) fn inside(b: f64, from: f64, to: f64) -> bool {
    b >= from - 1e-6 && b < to - 1e-6
}

/// Who plays a part, and how loud beside the others.
pub(crate) fn player(voice: Voice, level_db: f64) -> Player {
    Player {
        level_db: Some(level_db),
        ..Player::new(voice)
    }
}

/// A note of our own.
pub(crate) fn tone(hz: f64, beat: f64, beats: f64, velocity: f64, why: String) -> Note {
    let hz = rounded(hz);
    Note {
        beat: rounded(beat),
        beats: rounded(beats),
        hz: Some(hz),
        midi: Some(rounded(69.0 + 12.0 * log2(hz / 440.0))),
        drum: None,
        velocity: rounded(velocity.clamp(0.0, 1.0)),
        pan: 0.0,
        claim: None,
        why: Some(why),
    }
}

/// A drum of our own.
pub(crate) fn hit(drum: Drum, beat: f64, velocity: f64, why: &str) -> Note {
    Note {
        hz: None,
        midi: None,
        drum: Some(drum),
        ..tone(1.0, beat, 0.25, velocity, why.to_owned())
    }
}

/// A composed note at another time and strength, and what was done to it.
pub(crate) fn like(n: &Note, beat: f64, beats: f64, strength: f64, done: &str) -> Note {
    let why = match (&n.why, done) {
        (Some(why), "") => why.clone(),
        (Some(why), done) => format!("{why}; {done}"),
        (None, done) => done.to_owned(),
    };
    Note {
        beat: rounded(beat),
        beats: rounded(beats),
        velocity: rounded((n.velocity * strength).clamp(0.0, 1.0)),
        why: Some(why),
        ..n.clone()
    }
}

/// A note so many octaves higher or lower.
pub(crate) fn moved(mut n: Note, octaves: i32) -> Note {
    if octaves != 0 {
        n.hz = n.hz.map(|hz| rounded(hz * 2f64.powi(octaves)));
        n.midi = n.midi.map(|m| m + f64::from(12 * octaves));
        let word = if octaves.abs() == 1 {
            "octave"
        } else {
            "octaves"
        };
        let way = if octaves > 0 { "higher" } else { "lower" };
        let why = n.why.unwrap_or_default();
        n.why = Some(format!("{why}; {} {word} {way}", octaves.abs()));
    }
    n
}

/// A composed score, read by part.
pub(crate) struct Composed(pub(crate) Score);

impl Composed {
    pub(crate) fn new(spec: &Spec) -> Result<Self> {
        Ok(Self(compose(spec)?))
    }

    pub(crate) fn part(&self, name: &str) -> &[Note] {
        let mut parts = self.0.parts.iter();
        parts.find(|p| p.name == name).map_or(&[], |p| &p.notes)
    }

    /// Beats from the beginning to the end of its last bar.
    pub(crate) fn end(&self) -> f64 {
        self.0.length_beats
    }

    /// The home note in Hz.
    pub(crate) fn tonic_hz(&self) -> f64 {
        let settings = self.0.made_by.settings.as_ref();
        settings
            .and_then(|s| s.get("tonic_hz")?.as_f64())
            .unwrap_or(220.0)
    }

    /// The held chords: the pad's notes that begin together, from low to high.
    pub(crate) fn chords(&self) -> impl Iterator<Item = &[Note]> {
        self.part("pad").chunk_by(|a, b| a.beat == b.beat)
    }

    /// The chord that is held at a beat.
    pub(crate) fn chord_at(&self, beat: f64) -> &[Note] {
        let held = self.chords().take_while(|c| c[0].beat <= beat + 1e-9);
        held.last().unwrap_or(&[])
    }

    /// A held part, `octaves` from where it was composed, with a strength for each beat.
    pub(crate) fn held(
        &self,
        part: &str,
        octaves: i32,
        strength: impl Fn(f64) -> f64,
    ) -> Vec<Note> {
        self.part(part)
            .iter()
            .filter(|n| strength(n.beat) > 0.0)
            .map(|n| moved(like(n, n.beat, n.beats, strength(n.beat), ""), octaves))
            .collect()
    }

    /// A tune in one line: each note lasts until the next, unless there is a rest between them.
    pub(crate) fn sung(&self, octaves: i32, strength: impl Fn(f64) -> f64) -> Vec<Note> {
        let notes = self.part("melody");
        let mut line = Vec::new();
        for (i, n) in notes.iter().enumerate() {
            let next = notes.get(i + 1).map_or(self.end(), |m| m.beat);
            let rest = next - (n.beat + n.beats);
            let beats = if rest < 0.6 { next - n.beat } else { n.beats };
            if strength(n.beat) > 0.0 {
                line.push(moved(like(n, n.beat, beats, strength(n.beat), ""), octaves));
            }
        }
        line
    }

    /// Whether the tune is silent in the four bars around a beat.
    pub(crate) fn rests(&self, beat: f64) -> bool {
        let phrase = (beat / 16.0).floor();
        let mut tune = self.part("melody").iter();
        !tune.any(|n| (n.beat / 16.0).floor() == phrase)
    }

    /// The drums, each through `with`: another drum and strength at its beat, or none.
    pub(crate) fn drums(&self, with: impl Fn(Drum, f64) -> Option<(Drum, f64)>) -> Vec<Note> {
        let one = |n: &Note| {
            let (drum, strength) = with(n.drum?, n.beat)?;
            let hit = like(n, n.beat, n.beats, strength, "the composer's beat");
            (hit.velocity > 0.02).then_some(Note {
                drum: Some(drum),
                ..hit
            })
        };
        self.part("drums").iter().filter_map(one).collect()
    }
}

/// How a chord is struck in a bar: beat, length and strength of each stroke.
pub(crate) type Strokes = &'static [(f64, f64, f64)];

/// Late and long chords, with a stroke that leans on the next bar.
pub(crate) const LAZY: [Strokes; 4] = [
    &[(0.0, 4.0, 1.0)],
    &[(0.0, 2.5, 1.0), (2.5, 1.5, 0.62)],
    &[(0.0, 1.5, 1.0), (1.5, 2.5, 0.72)],
    &[(0.0, 1.5, 1.0), (1.5, 1.0, 0.6), (2.5, 1.5, 0.75)],
];

/// The held chords, struck. `pattern` gives the strokes of the bar that begins at a beat; the voices of a stroke
/// follow one another from below, `strum` beats apart.
pub(crate) fn struck(from: &Composed, strum: f64, pattern: impl Fn(f64) -> Strokes) -> Vec<Note> {
    let mut notes = Vec::new();
    for chord in from.chords() {
        let bars = (chord[0].beats / 4.0).ceil().max(1.0) as u32;
        for start in (0..bars).map(|b| chord[0].beat + 4.0 * f64::from(b)) {
            let left = chord[0].beat + chord[0].beats - start;
            for &(at, beats, strength) in pattern(start).iter().filter(|s| s.0 < left) {
                for (i, n) in chord.iter().enumerate() {
                    let at = start + at + strum * i as f64;
                    notes.push(like(n, at, beats, strength, "struck"));
                }
            }
        }
    }
    notes
}

/// The parts of a score as the format wants them: without empty ones, each in the order of its beats and pitches. A
/// note that would begin at or after the end is a mistake of ours, so nothing is dropped here.
pub(crate) fn finished(parts: Vec<Written>) -> Vec<Part> {
    let parts = parts.into_iter().filter(|(_, _, notes)| !notes.is_empty());
    let sorted = parts.map(|(name, role, mut notes)| {
        let pitch = |n: &Note| n.midi.unwrap_or(n.drum.map_or(0.0, |d| f64::from(d as u8)));
        notes.sort_by(|a, b| {
            let by_pitch = pitch(a).total_cmp(&pitch(b));
            a.beat.total_cmp(&b.beat).then(by_pitch)
        });
        Part {
            name: name.to_owned(),
            role,
            notes,
        }
    });
    sorted.collect()
}

/// Which sources of the manifest stand behind the notes of each part, from the claims that they carry; a part that is
/// wholly composed has none.
pub(crate) fn behind(parts: &[Part]) -> BTreeMap<String, Vec<&'static str>> {
    let of = |part: &Part| {
        let claims = part.notes.iter().filter_map(|n| n.claim.as_deref());
        let mut all: Vec<&'static str> = Vec::new();
        for source in claims.flat_map(sources_of) {
            if !all.contains(source) {
                all.push(source);
            }
        }
        all.sort_unstable();
        (part.name.clone(), all)
    };
    parts.iter().map(of).collect()
}
