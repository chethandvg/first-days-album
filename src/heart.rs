// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Track 3, first heartbeat. A slow piece through which a faster heart runs: the median rates of human embryos from
//! the sixth to the tenth week of gestation, in real time. Every beat of the heart stands at its own second, and a harp
//! or a guitar runs along with it. The chords, the tune and the bass are composed by biological-harmony.
//!
//! Two rules hold in every version. Once the heart has begun it does not pause. And it does not stop: at the end
//! the whole music fades while it goes on.

use crate::Result;
use crate::data::{FIRST_WEEKS, HEART_BETWEEN, LAST_WEEKS, heart_at, heart_in_week};
use crate::notes::{
    Composed, LAZY, Strokes, Written, behind, finished, hit, inside, like, moved, player, rounded,
    struck, tidy,
};
use crate::piece::{Draft, Fact, Label, Mark, Movement, Told, along};
use biological_harmony::{Drum, Genre, Note, Role, Spec, Tuning};
use functional_music_generators::{Bed, Echo, Ensemble, Fades, Motion, Player, Room, Voice};

/// How the slow music and the fast heart go together.
enum Pace {
    /// The music follows: two heartbeats to a beat, so it quickens with the heart from beat to beat, all the way.
    Follows,
    /// The music follows in steps: each week keeps its median, and in the last two bars the rate moves on to the next.
    Steps,
    /// The music stands: each week keeps its median, and a slow beat takes in two, two and a half or three heartbeats.
    Stands([f64; 5]),
}

/// What makes a version.
pub(crate) struct Version {
    genre: Genre,
    key: &'static str,
    mode: &'static str,
    tuning: Tuning,
    /// The bars of the composer's sections, and their energy.
    bars: &'static [u32],
    energy: &'static [f64],
    density: f64,
    pace: Pace,
    /// Beats before the heart begins, and beats after the last bar through which it goes on.
    lead: f64,
    after: f64,
    pub(crate) seed: u64,
}

/// The gains of the three versions in dB; `cargo run --release --example measure` measures them again.
pub(crate) const GAINS_DB: [f64; 3] = [-11.70, -10.23, -15.23];

pub(crate) const VERSIONS: [Version; 3] = [
    Version {
        genre: Genre::Calm,
        key: "F",
        mode: "major",
        tuning: Tuning::Just,
        bars: &[8, 16, 16, 16, 16, 8],
        energy: &[0.2, 0.45, 0.6, 0.75, 0.9, 0.3],
        density: 0.9,
        pace: Pace::Follows,
        lead: 16.0,
        after: 20.0,
        seed: 55,
    },
    Version {
        genre: Genre::Lofi,
        key: "Eb",
        mode: "major",
        tuning: Tuning::Equal,
        bars: &[12, 16, 16, 16, 12],
        energy: &[0.35, 0.6, 0.75, 0.85, 0.4],
        density: 0.5,
        pace: Pace::Steps,
        lead: 8.0,
        after: 20.0,
        seed: 91,
    },
    Version {
        genre: Genre::Cinematic,
        key: "D",
        mode: "major",
        tuning: Tuning::Just,
        bars: &[12, 12, 12, 12, 8],
        energy: &[0.3, 0.5, 0.75, 1.0, 0.35],
        density: 0.5,
        pace: Pace::Stands([2.0, 2.5, 3.0, 3.0, 3.0]),
        lead: 16.0,
        after: 16.0,
        seed: 81,
    },
];

/// One beat of the heart.
struct Beat {
    beat: f64,
    /// The week of gestation that the music is in, from 6 to 10, and the age.
    week: u32,
    weeks: f64,
    rate: f64,
    claim: String,
    /// Beats of the music until the next one.
    gap: f64,
}

/// The heart laid out on the beats of the music, with the tempo that lets every beat last its real time.
struct Heart {
    beats: Vec<Beat>,
    tempo: Vec<(f64, f64)>,
    /// Where each of the composer's sections begins, and the end of the last.
    sections: Vec<f64>,
    end: f64,
}

impl Heart {
    fn new(v: &Version) -> Result<Self> {
        let mut sections = vec![0.0];
        for bars in v.bars {
            sections.push(sections.last().unwrap_or(&0.0) + 4.0 * f64::from(*bars));
        }
        let composed = sections[v.bars.len()];
        let end = composed + v.after;
        let mut beats: Vec<Beat> = Vec::new();
        let mut tempo: Vec<(f64, f64)> = Vec::new();
        let mut put = |beat: f64, week: usize, weeks: f64, per_beat: f64| -> Result<()> {
            let (rate, claim) = heart_at(weeks)?;
            let bpm = rate / per_beat;
            // The music before the heart already has its pace.
            let from = if tempo.is_empty() { 0.0 } else { beat };
            if tempo.last().is_none_or(|t| t.1 != bpm) {
                tempo.push((rounded(from), bpm));
            }
            beats.push(Beat {
                beat,
                week: 6 + week as u32,
                weeks,
                rate,
                claim,
                gap: 1.0 / per_beat,
            });
            Ok(())
        };
        match v.pace {
            Pace::Follows => {
                let many = (2.0 * (composed - v.lead)) as u32;
                for i in 0..(2.0 * (end - v.lead)) as u32 {
                    let x = f64::from(i.min(many)) / f64::from(many);
                    let weeks = FIRST_WEEKS + (LAST_WEEKS - FIRST_WEEKS) * x;
                    put(v.lead + 0.5 * f64::from(i), weeks as usize - 6, weeks, 2.0)?;
                }
            }
            Pace::Steps => {
                for i in 0..(2.0 * (end - v.lead)) as u32 {
                    let beat = v.lead + 0.5 * f64::from(i);
                    let week = sections[1..v.bars.len()].partition_point(|s| *s <= beat);
                    let until = sections[week + 1];
                    let on = if week + 1 < v.bars.len() {
                        ((beat - (until - 8.0)) / 8.0).max(0.0)
                    } else {
                        0.0
                    };
                    put(beat, week, FIRST_WEEKS + week as f64 + on, 2.0)?;
                }
            }
            Pace::Stands(per_beat) => {
                for (week, per_beat) in per_beat.into_iter().enumerate() {
                    let from = if week == 0 { v.lead } else { sections[week] };
                    let to = if week == 4 { end } else { sections[week + 1] };
                    for i in 0..((to - from) * per_beat).round() as u32 {
                        let beat = from + f64::from(i) / per_beat;
                        put(beat, week, FIRST_WEEKS + week as f64, per_beat)?;
                    }
                }
            }
        }
        Ok(Self {
            beats,
            tempo,
            sections,
            end,
        })
    }

    /// The heart itself: two soft low sounds for each beat, the second one quieter and three eighths of the way to the
    /// next beat, so that it stays inside the beat also when the heart is fast.
    fn thumps(&self) -> Vec<Note> {
        let mut notes = Vec::new();
        let begin = self.beats[0].beat;
        for b in &self.beats {
            // It comes from far away, over its first eight beats.
            let near = along(b.beat, &[(begin, 0.45), (begin + 8.0, 1.0)]);
            let why = format!(
                "{} beats a minute at {:.2} weeks of gestation",
                tidy(b.rate, 1),
                b.weeks
            );
            let mut first = hit(Drum::Kick, b.beat, 0.78 * near, &why);
            first.claim = Some(b.claim.clone());
            first.beats = rounded(0.5 * b.gap);
            let mut second = hit(
                Drum::TomLow,
                b.beat + 0.375 * b.gap,
                0.36 * near,
                "the softer second sound of the same beat; where it falls is our choice",
            );
            second.beats = rounded(0.4 * b.gap);
            notes.extend([first, second]);
        }
        notes
    }

    /// One note of the chord that is held for every beat of the heart, up and down through `steps`, places in the chord
    /// from its lowest note. `strength` is 0 where the hands rest.
    fn run(
        &self,
        from: &Composed,
        steps: &[usize],
        octaves: i32,
        strength: impl Fn(f64, usize) -> f64,
    ) -> Vec<Note> {
        let mut notes = Vec::new();
        for (i, b) in self.beats.iter().enumerate() {
            let much = strength(b.beat, i);
            let chord = from.chord_at(b.beat.min(from.end() - 1e-3));
            if much <= 0.0 || chord.is_empty() {
                continue;
            }
            let step = steps[i % steps.len()];
            let mut n = moved(
                chord[step % chord.len()].clone(),
                (step / chord.len()) as i32 + octaves,
            );
            n.why = Some(format!(
                "on a beat of the heart, {} beats a minute; the note is one of the chord ({})",
                tidy(b.rate, 1),
                n.why.unwrap_or_default()
            ));
            let accent = if i % 8 == 0 {
                1.15
            } else if i % 2 == 0 {
                0.95
            } else {
                0.78
            };
            let mut n = like(&n, b.beat, 2.0, much * accent, "");
            n.claim = Some(b.claim.clone());
            n.pan = [-0.35, 0.2, -0.1, 0.35][step % 4];
            notes.push(n);
        }
        notes
    }

    /// The weeks in words: for each its number, the place of its first beat, a few words and a sentence. The numbers are those
    /// that the heart has from there to the next week, also where it moves.
    fn weeks(&self) -> Result<Vec<(u32, &Beat, String, String)>> {
        let mut weeks = Vec::new();
        for week in 6..=10u32 {
            let (beats, last) = self.week(week);
            let first = beats[0].rate;
            let rates = || beats.iter().map(|b| b.rate);
            let most = rates().fold(0.0, f64::max) - rates().fold(f64::INFINITY, f64::min);
            let (median, _) = heart_in_week(week)?;
            let number = tidy(median, 0);
            let (short, text) = if most == 0.0 {
                (
                    format!("{number} beats a minute"),
                    format!("{number} beats a minute"),
                )
            } else if beats[1].rate == first {
                (
                    format!("{number} beats a minute"),
                    format!(
                        "{number} beats a minute; in its last two bars the heart moves on to {last:.0}"
                    ),
                )
            } else if most < 2.0 {
                (
                    format!("about {number} beats a minute"),
                    format!(
                        "the heart hardly changes, about {number} beats a minute, the median of the week"
                    ),
                )
            } else if first == median {
                (
                    format!("from {first:.0} to {last:.0} beats a minute"),
                    format!(
                        "{first:.0} beats a minute, and towards its end the heart quickens to {last:.0}"
                    ),
                )
            } else {
                (
                    format!("from {first:.0} to {last:.0} beats a minute"),
                    format!(
                        "the heart quickens from {first:.0} to {last:.0} beats a minute; {number}, the median of the week, stands in its middle"
                    ),
                )
            };
            let text = if week == 6 {
                format!(
                    "The heartbeat of human embryos, median rates of many pregnancies. Week 6 of gestation: {text}."
                )
            } else {
                format!("Week {week}: {text}.")
            };
            weeks.push((week, &beats[0], format!("Week {week}: {short}"), text));
        }
        Ok(weeks)
    }

    /// The beats of a week, and the rate that follows them: that of the next week's first beat, or their own last one.
    fn week(&self, week: u32) -> (&[Beat], f64) {
        let from = self.beats.partition_point(|b| b.week < week);
        let to = self.beats.partition_point(|b| b.week <= week);
        (
            &self.beats[from..to],
            self.beats[to.min(self.beats.len() - 1)].rate,
        )
    }

    /// The rate while it moves, for the large letters: all the way in small steps, or, where it moves quickly at the end of a
    /// week, from where to where. `at` gives the second of a beat.
    fn counts(&self, pace: &Pace, at: impl Fn(f64) -> f64) -> Vec<Label> {
        /// Seconds from one number to the next.
        const EVERY_S: f64 = 4.0;
        let mut counts = Vec::new();
        for week in 6..=10u32 {
            let (beats, last) = self.week(week);
            match pace {
                Pace::Follows => {
                    let (mut said, mut number) = (at(beats[0].beat), f64::NAN);
                    for b in beats {
                        let t = at(b.beat);
                        if t - said >= EVERY_S && b.rate.round() != number {
                            (said, number) = (t, b.rate.round());
                            counts.push(Label {
                                t,
                                text: format!("Week {week}: {number} beats a minute"),
                            });
                        }
                    }
                }
                Pace::Steps => {
                    let first = beats[0].rate;
                    if let Some(moves) = beats.iter().find(|b| b.rate != first) {
                        counts.push(Label {
                            t: at(moves.beat),
                            text: format!(
                                "Week {week}: from {first:.0} to {last:.0} beats a minute"
                            ),
                        });
                    }
                }
                Pace::Stands(_) => {}
            }
        }
        counts
    }
}

/// What is held under the last bar is held to the very end.
fn held_on(mut notes: Vec<Note>, from: &Composed, end: f64) -> Vec<Note> {
    for n in &mut notes {
        if n.beat + n.beats >= from.end() - 1e-6 {
            n.beats = rounded(end - n.beat);
        }
    }
    notes
}

/// Strings, a soft piano, a harp on the heart, a voice that hums.
fn calm(from: &Composed, h: &Heart) -> (Vec<Written>, Ensemble) {
    let s = &h.sections;
    let grow = |b: f64| {
        along(
            b,
            &[
                (0.0, 0.85),
                (s[2], 0.95),
                (s[4], 1.1),
                (s[5] - 1.0, 1.15),
                (s[5], 0.9),
                (h.end, 0.85),
            ],
        )
    };
    const DOWN: Strokes = &[(0.0, 4.0, 1.0)];
    const REST: Strokes = &[];
    let parts: Vec<Written> = vec![
        (
            "strings",
            Role::Pad,
            held_on(
                from.held("pad", 0, |b| if b < 16.0 { 0.8 } else { grow(b) }),
                from,
                h.end,
            ),
        ),
        // The chord is touched once every two bars, so that the slow music has a ground to stand on.
        (
            "piano",
            Role::Pad,
            struck(from, 0.03, |b| {
                if (b / 4.0) as u32 % 2 == 0 {
                    DOWN
                } else {
                    REST
                }
            }),
        ),
        (
            "deep",
            Role::Bass,
            held_on(
                from.held("bass", 0, |b| if b < 16.0 { 0.0 } else { 1.0 }),
                from,
                h.end,
            ),
        ),
        (
            "tune",
            Role::Lead,
            from.sung(-1, |b| {
                if inside(b, s[1], s[2]) || inside(b, s[3], h.end) {
                    1.0
                } else {
                    0.0
                }
            }),
        ),
        (
            "voice",
            Role::Voice,
            from.sung(-1, |b| {
                if inside(b, s[2], s[3]) {
                    0.95
                } else if inside(b, s[4], s[5]) {
                    0.85
                } else {
                    0.0
                }
            }),
        ),
        (
            "harp",
            Role::Pluck,
            h.run(from, &[0, 2, 1, 3, 2, 4, 3, 1], 0, |b, i| {
                let much = along(
                    b,
                    &[
                        (16.0, 0.35),
                        (32.0, 0.75),
                        (s[3], 0.9),
                        (s[5], 1.0),
                        (s[5] + 1.0, 0.75),
                        (h.end, 0.55),
                    ],
                );
                // At first and at last only every second beat.
                if (b < s[1] || b >= s[5]) && i % 2 == 1 {
                    0.0
                } else {
                    much
                }
            }),
        ),
        (
            "bells",
            Role::Bell,
            from.held(
                "bells",
                0,
                |b| if inside(b, s[2], s[5]) { 0.8 } else { 0.0 },
            ),
        ),
        ("heart", Role::Drums, h.thumps()),
    ];
    let slow = |seconds, lift, db| Motion::Slow { seconds, lift, db };
    let band = Ensemble {
        room: Room {
            seconds: 3.6,
            soft_hz: 4600.0,
            before_s: 0.025,
            share: 1.0,
        },
        echo: Echo {
            beats: 1.5,
            feedback: 0.3,
            level: 0.4,
        },
        fades: Fades {
            in_s: 0.05,
            out_s: 14.0,
        },
        tail_s: 1.0,
        ..Ensemble::new([
            (
                "strings",
                Player {
                    room: 0.4,
                    spread: 0.25,
                    motion: slow(44.0, 0.12, 1.5),
                    attack_s: Some(1.5),
                    release_s: Some(3.0),
                    ..player(Voice::Strings, -16.0)
                },
            ),
            (
                "piano",
                Player {
                    room: 0.35,
                    spread: 0.3,
                    loose_ms: 8.0,
                    ..player(Voice::FeltPiano, -15.0)
                },
            ),
            (
                "deep",
                Player {
                    room: 0.1,
                    ..player(Voice::Deep, -17.0)
                },
            ),
            (
                "tune",
                Player {
                    room: 0.42,
                    echo: 0.12,
                    loose_ms: 10.0,
                    soft_hz: Some([1400.0, 5200.0]),
                    ..player(Voice::FeltPiano, -6.5)
                },
            ),
            (
                "voice",
                Player {
                    room: 0.45,
                    echo: 0.1,
                    ..player(Voice::Hum, -12.0)
                },
            ),
            (
                "harp",
                Player {
                    room: 0.35,
                    spread: 0.3,
                    ..player(Voice::Harp, -10.0)
                },
            ),
            (
                "bells",
                Player {
                    room: 0.5,
                    echo: 0.2,
                    loose_ms: 10.0,
                    ..player(Voice::MusicBox, -7.0)
                },
            ),
            (
                "heart",
                Player {
                    room: 0.16,
                    ..player(Voice::Heart, 1.5)
                },
            ),
        ])
    };
    (parts, band)
}

/// A felt piano, a round bass and lazy drums that come in with the seventh week. Their closed hats are the heart.
fn lofi(from: &Composed, h: &Heart) -> (Vec<Written>, Ensemble) {
    let s = &h.sections;
    let chords = |b: f64| {
        if b >= from.end() - 4.0 || b < s[1] {
            LAZY[0]
        } else if (b / 4.0) as u32 % 4 == 3 {
            LAZY[3]
        } else if inside(b, s[2], s[4]) {
            LAZY[2]
        } else {
            LAZY[1]
        }
    };
    let mut drums = from.drums(|d, b| {
        let on = inside(b, s[1], s[4] + 32.0);
        match d {
            Drum::Kick | Drum::Snare => on.then_some((d, if b >= s[4] { 0.75 } else { 1.0 })),
            Drum::Rim => on.then_some((d, 0.7)),
            // The composer's hats stay away: the heart has their place.
            _ => None,
        }
    });
    for (i, b) in h.beats.iter().enumerate() {
        if inside(b.beat, s[1], s[4] + 32.0) {
            let mut n = hit(
                Drum::HatClosed,
                b.beat,
                if i % 2 == 0 { 0.30 } else { 0.40 },
                &format!(
                    "a light stroke for each beat of the heart, {} beats a minute",
                    tidy(b.rate, 1)
                ),
            );
            n.pan = 0.2;
            n.claim = Some(b.claim.clone());
            drums.push(n);
        }
    }
    let parts: Vec<Written> = vec![
        ("keys", Role::Pad, struck(from, 0.016, chords)),
        (
            "strings",
            Role::Pad,
            held_on(
                from.held("pad", 0, |b| if b >= s[2] || b < 8.0 { 1.0 } else { 0.7 }),
                from,
                h.end,
            ),
        ),
        (
            "bass",
            Role::Bass,
            held_on(
                from.held("bass", 0, |b| if b < 16.0 { 0.0 } else { 1.0 }),
                from,
                h.end,
            ),
        ),
        (
            "voice",
            Role::Lead,
            from.sung(-1, |b| if b >= 16.0 { 1.0 } else { 0.0 }),
        ),
        (
            "guitar",
            Role::Pluck,
            h.run(from, &[0, 2, 3, 1, 4, 2, 3, 1], 0, |b, _| {
                if inside(b, s[2], s[4]) { 0.75 } else { 0.0 }
            }),
        ),
        (
            "bells",
            Role::Bell,
            from.held(
                "bells",
                0,
                |b| if inside(b, s[1], s[4]) { 0.8 } else { 0.0 },
            ),
        ),
        ("heart", Role::Drums, h.thumps()),
        ("drums", Role::Drums, drums),
    ];
    let band = Ensemble {
        room: Room {
            seconds: 1.8,
            soft_hz: 4000.0,
            before_s: 0.012,
            share: 1.0,
        },
        echo: Echo {
            beats: 0.75,
            feedback: 0.3,
            level: 0.5,
        },
        bed: Some(Bed {
            level: 0.10,
            colour: 0.45,
            waves: 0.0,
        }),
        wobble: 5.0,
        top_hz: 8000.0,
        fades: Fades {
            in_s: 0.02,
            out_s: 13.0,
        },
        tail_s: 1.0,
        ..Ensemble::new([
            (
                "keys",
                Player {
                    room: 0.3,
                    spread: 0.5,
                    release_s: Some(0.6),
                    loose_ms: 9.0,
                    soft_hz: Some([1100.0, 4200.0]),
                    ..player(Voice::FeltPiano, -9.5)
                },
            ),
            (
                "strings",
                Player {
                    room: 0.35,
                    spread: 0.3,
                    ..player(Voice::Strings, -20.0)
                },
            ),
            (
                "bass",
                Player {
                    room: 0.03,
                    loose_ms: 6.0,
                    ..player(Voice::PluckedBass, -12.0)
                },
            ),
            (
                "voice",
                Player {
                    room: 0.4,
                    echo: 0.2,
                    loose_ms: 8.0,
                    ..player(Voice::Hum, -11.0)
                },
            ),
            (
                "guitar",
                Player {
                    room: 0.3,
                    spread: 0.4,
                    soft_hz: Some([1200.0, 4200.0]),
                    ..player(Voice::Guitar, -8.0)
                },
            ),
            (
                "bells",
                Player {
                    room: 0.35,
                    echo: 0.25,
                    spread: 0.6,
                    loose_ms: 10.0,
                    ..player(Voice::Kalimba, -6.0)
                },
            ),
            (
                "heart",
                Player {
                    room: 0.1,
                    ..player(Voice::Heart, -1.0)
                },
            ),
            (
                "drums",
                Player {
                    room: 0.12,
                    soft_hz: Some([2200.0, 6000.0]),
                    ..player(Voice::Kit, 1.5)
                },
            ),
        ])
    };
    (parts, band)
}

/// Wide strings that take minutes to grow, a harp on the heart, low drums far away.
fn cinematic(from: &Composed, h: &Heart) -> (Vec<Written>, Ensemble) {
    let s = &h.sections;
    let grow = |b: f64| {
        along(
            b,
            &[
                (0.0, 0.75),
                (s[1], 0.8),
                (s[2], 0.9),
                (s[3], 1.05),
                (s[4] - 1.0, 1.2),
                (s[4], 0.8),
                (h.end, 0.7),
            ],
        )
    };
    let parts: Vec<Written> = vec![
        (
            "strings",
            Role::Pad,
            held_on(from.held("pad", 0, grow), from, h.end),
        ),
        (
            "choir",
            Role::Pad,
            held_on(
                from.held("pad", 0, |b| {
                    if inside(b, s[2], s[4]) {
                        grow(b)
                    } else if b >= s[4] {
                        0.4
                    } else {
                        0.0
                    }
                }),
                from,
                h.end,
            ),
        ),
        (
            "deep",
            Role::Bass,
            held_on(
                from.held("bass", 0, |b| if b < 16.0 { 0.0 } else { grow(b) }),
                from,
                h.end,
            ),
        ),
        (
            "tune",
            Role::Lead,
            from.sung(-1, |b| {
                if inside(b, s[1], s[3]) || b >= s[4] {
                    1.0
                } else if inside(b, s[3], s[4]) {
                    0.9
                } else {
                    0.0
                }
            }),
        ),
        (
            "high",
            Role::Lead,
            from.sung(0, |b| if inside(b, s[3], s[4]) { 0.9 } else { 0.0 }),
        ),
        (
            "harp",
            Role::Pluck,
            h.run(from, &[0, 1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1], 0, |b, _| {
                along(
                    b,
                    &[
                        (16.0, 0.4),
                        (s[1], 0.6),
                        (s[2], 0.8),
                        (s[4] - 1.0, 1.0),
                        (s[4], 0.65),
                        (h.end, 0.5),
                    ],
                )
            }),
        ),
        (
            "light",
            Role::Texture,
            from.held("pad", 1, |b| if inside(b, s[3], s[4]) { 0.8 } else { 0.0 }),
        ),
        ("heart", Role::Drums, h.thumps()),
        (
            "drums",
            Role::Drums,
            from.drums(|d, b| {
                let on = inside(b, s[2], s[4]);
                match d {
                    Drum::Kick | Drum::TomLow | Drum::TomHigh => on.then_some((
                        if d == Drum::Kick { Drum::TomLow } else { d },
                        along(b, &[(s[2], 0.45), (s[4], 0.95)]),
                    )),
                    _ => None,
                }
            }),
        ),
    ];
    let slow = |seconds, lift, db| Motion::Slow { seconds, lift, db };
    let band = Ensemble {
        room: Room {
            seconds: 5.0,
            soft_hz: 4800.0,
            before_s: 0.035,
            share: 1.0,
        },
        echo: Echo {
            beats: 1.0,
            feedback: 0.3,
            level: 0.4,
        },
        fades: Fades {
            in_s: 0.05,
            out_s: 15.0,
        },
        tail_s: 1.0,
        ..Ensemble::new([
            (
                "strings",
                Player {
                    room: 0.45,
                    spread: 0.35,
                    motion: slow(47.0, 0.15, 1.5),
                    attack_s: Some(1.8),
                    release_s: Some(3.4),
                    ..player(Voice::Strings, -14.0)
                },
            ),
            (
                "choir",
                Player {
                    room: 0.55,
                    spread: 0.3,
                    attack_s: Some(1.6),
                    release_s: Some(3.4),
                    ..player(Voice::Choir, -16.0)
                },
            ),
            (
                "deep",
                Player {
                    room: 0.12,
                    ..player(Voice::Deep, -15.0)
                },
            ),
            (
                "tune",
                Player {
                    room: 0.45,
                    echo: 0.12,
                    bright: 0.6,
                    ..player(Voice::Flute, -8.5)
                },
            ),
            (
                "high",
                Player {
                    room: 0.55,
                    echo: 0.15,
                    bright: 0.65,
                    attack_s: Some(0.5),
                    release_s: Some(1.2),
                    ..player(Voice::Strings, -10.0)
                },
            ),
            (
                "harp",
                Player {
                    room: 0.4,
                    spread: 0.35,
                    ..player(Voice::Harp, -8.0)
                },
            ),
            (
                "light",
                Player {
                    room: 0.7,
                    motion: slow(53.0, 0.2, 2.0),
                    ..player(Voice::Shimmer, -20.0)
                },
            ),
            (
                "heart",
                Player {
                    room: 0.2,
                    ..player(Voice::Heart, 3.0)
                },
            ),
            (
                "drums",
                Player {
                    room: 0.45,
                    loose_ms: 5.0,
                    soft_hz: Some([900.0, 2600.0]),
                    ..player(Voice::Kit, 0.0)
                },
            ),
        ])
    };
    (parts, band)
}

/// Writes the parts of a version and gives it its band.
type Arrange = fn(&Composed, &Heart) -> (Vec<Written>, Ensemble);
const ARRANGE: [Arrange; 3] = [calm, lofi, cinematic];

/// Composes a version of the track from the dataset's heart rates.
pub(crate) fn compose(version: usize, seed: u64) -> Result<Draft> {
    let v = &VERSIONS[version];
    let heart = Heart::new(v)?;
    let spec = Spec {
        key: Some(v.key.to_owned()),
        mode: Some(v.mode.to_owned()),
        tuning: Some(v.tuning),
        bars: Some(v.bars.iter().sum()),
        section_bars: Some(v.bars.to_vec()),
        energy: Some(v.energy.to_vec()),
        density: v.density,
        parts: Some(
            ["pad", "bass", "melody", "bells", "drums"]
                .map(str::to_owned)
                .to_vec(),
        ),
        ..Spec::new(v.genre, seed)
    };
    let from = Composed::new(&spec)?;
    let (parts, band) = ARRANGE[version](&from, &heart);
    let parts = finished(parts);
    let behind = behind(&parts);

    // Where a beat of the music falls, in seconds; the tempo changes with the heart.
    let mut second = 0.0;
    let mut steps: Vec<[f64; 3]> = Vec::with_capacity(heart.tempo.len());
    for &(beat, bpm) in &heart.tempo {
        if let Some(&[from, at, pace]) = steps.last() {
            second = at + (beat - from) * pace;
        }
        steps.push([beat, second, 60.0 / bpm]);
    }
    let at = |beat: f64| {
        let i = steps.partition_point(|s| s[0] <= beat).max(1) - 1;
        steps[i][1] + (beat - steps[i][0]) * steps[i][2]
    };

    let begin = at(heart.beats[0].beat);
    let told = heart.beats.iter().map(|b| Told {
        part: "heart",
        beat: b.beat,
        at: at(b.beat) - begin,
        values: vec![("rate", b.rate), ("weeks", b.weeks)],
        source: if b.claim == HEART_BETWEEN {
            "between"
        } else {
            "medians"
        },
    });
    let told: Vec<Told> = told.collect();

    let mut marks = vec![Mark::new(
        0.0,
        "Before the heartbeat",
        // No time: a film and a short say this too, and their clocks are others.
        "Slow chords. The heartbeat of human embryos has not begun yet.",
    )];
    for (week, first, short, text) in heart.weeks()? {
        let (median, claim) = heart_in_week(week)?;
        marks.push(Mark {
            value: Some(median),
            claim: Some(claim),
            ..Mark::new(at(first.beat), &short, &text)
        });
    }
    marks.push(Mark::new(at(from.end() + 8.0), "The music fades, the heart goes on", "The whole music fades. The heartbeat does not stop; it goes on until it is out of hearing."));
    marks.sort_by(|a, b| a.t.total_cmp(&b.t));

    let end = at(heart.end) + band.tail_s;
    // The composer's sections, as the film shows them.
    let last = v.bars.len();
    let cut = |k: usize| at(heart.sections[k]);
    let (one, two) = if last == 6 { (2, 5) } else { (1, 4) };
    // Who plays with the heart: a harp from its first beats on, or a guitar in the middle of the piece.
    let with = if parts.iter().any(|p| p.name == "harp") {
        "harp"
    } else {
        "guitar"
    };
    let opens = if with == "harp" {
        "A form opens a little with every beat of the heart, and with the harp that plays on it."
    } else {
        "A form opens a little with every beat of the heart."
    };
    let movements = vec![
        Movement::new(
            "Before the heartbeat",
            "field",
            0.0,
            begin,
            "Slow chords, each note of them a hill in the mist.",
        ),
        Movement::new(
            "The heart begins",
            "pulse",
            begin,
            cut(one),
            &format!(
                "{opens} It is no picture of a heart. The rest of the music is heard and not drawn."
            ),
        ),
        Movement::new(
            "Week by week",
            "rain",
            cut(one),
            cut(two),
            &format!(
                "The even stream is the heart. The {with}, the tune and the bass fall with it as light on water; the rest of the music is heard and not drawn."
            ),
        ),
        Movement::new(
            "The last week",
            "pulse",
            cut(two),
            end,
            "The form again. It goes on moving while the picture grows dark.",
        ),
    ];
    // The line between the medians is a source only where the heart moves on it.
    let mut facts = vec![Fact::Hearts];
    if behind.values().flatten().any(|s| *s == "between") {
        facts.push(Fact::Measured(HEART_BETWEEN, "between"));
    }
    Ok(Draft {
        tempo: heart.tempo.clone(),
        length_beats: heart.end,
        parts,
        spec,
        composer: from.0.made_by.version.clone(),
        band,
        told,
        marks,
        counts: heart.counts(&v.pace, at),
        movements,
        facts,
        behind,
        about: None,
        factor: 1.0,
    })
}
