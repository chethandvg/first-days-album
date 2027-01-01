// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Track 2, the clock. In the cells from which a spine will be made a clock ticks, and with every tick one more
//! segment is cut off, from the head to the tail. One tick is two bars here, and the tempo follows from it. With each
//! tick the spine sounds one note higher, from the home note again in every region, and a pattern under it has one step
//! more. The mouse's clock, which runs faster, meets the human one now and then. The chords, the tune, the bass
//! and the drums around them are composed by biological-harmony, whose sections are as long as the regions.

use crate::data::{ClockData, HUMAN_CLOCK, MOUSE_CLOCK, REGIONS, SEGMENTS};
use crate::notes::{
    Composed, LAZY, Written, behind, finished, hit, inside, like, moved, player, rounded, struck,
    tidy, tone,
};
use crate::piece::{Draft, Fact, Label, Mark, Movement, Told, along};
use crate::{AlbumError, Result};
use biological_harmony::{Drum, Genre, Note, Role, Scale, Spec, Tuning, euclid};
use functional_music_generators::{Bed, Echo, Ensemble, Fades, Motion, Player, Room, Voice};

/// The beats of one tick of the human clock: two bars.
const TICK: f64 = 8.0;
/// The places in a tick on which the pattern can have a step: eighths.
const PLACES: u32 = 16;

/// What makes a version: its genre, its key, and how much faster than life it runs.
pub(crate) struct Version {
    genre: Genre,
    key: &'static str,
    mode: &'static str,
    /// The five notes on which the spine climbs.
    ladder: &'static str,
    tuning: Tuning,
    /// How many times faster than life. The tempo follows from it and from the clock's period.
    pub(crate) factor: f64,
    /// Octaves from the composer's home note to the lowest note of the spine.
    octave: i32,
    /// How often the pattern is played in a tick.
    pub(crate) turns: u32,
    /// The energy of the head, the neck, the chest, the loins with the sacrum, and the tail.
    energy: [f64; 5],
    density: f64,
    pub(crate) seed: u64,
}

/// The gains of the three versions in dB; `cargo run --release --example measure` measures them again.
pub(crate) const GAINS_DB: [f64; 3] = [-10.06, -10.40, -12.50];

pub(crate) const VERSIONS: [Version; 3] = [
    Version {
        genre: Genre::Ambient,
        key: "D",
        mode: "major",
        ladder: "major-pentatonic",
        tuning: Tuning::Just,
        factor: 2700.0,
        octave: 1,
        turns: 1,
        energy: [0.25, 0.45, 0.8, 0.55, 0.3],
        density: 0.5,
        seed: 56,
    },
    Version {
        genre: Genre::Lofi,
        key: "F",
        mode: "major",
        ladder: "major-pentatonic",
        tuning: Tuning::Equal,
        factor: 3000.0,
        octave: 1,
        turns: 1,
        energy: [0.35, 0.6, 0.85, 0.6, 0.35],
        density: 0.5,
        seed: 8,
    },
    Version {
        genre: Genre::Electronic,
        key: "A",
        mode: "minor",
        ladder: "minor-pentatonic",
        tuning: Tuning::Equal,
        factor: 4000.0,
        octave: 1,
        turns: 2,
        energy: [0.35, 0.65, 1.0, 0.7, 0.3],
        density: 0.5,
        seed: 7,
    },
];

/// Some segments of the spine that lie together.
struct Region {
    name: &'static str,
    /// Its first segment, from 0.
    first: u32,
    count: u32,
}

/// A stretch in which the mouse's clock keeps one period.
struct Stretch {
    /// Its first region, by its number in the list, and the first one after it.
    from: usize,
    to: usize,
    period_h: f64,
}

/// A stroke of the mouse's clock.
struct Stroke {
    beat: f64,
    /// Hours from one stroke to the next here.
    period_h: f64,
    /// Whether the human clock ticks at the same moment.
    meets: bool,
}

/// The two clocks laid out on beats.
struct Clocks {
    data: ClockData,
    regions: Vec<Region>,
    /// The bars of the composer's sections; the loins and the sacrum share one.
    bars: Vec<u32>,
}

impl Clocks {
    fn new(data: ClockData) -> Self {
        let mut regions = Vec::new();
        let mut first = 0;
        for (name, count) in REGIONS {
            let count = count.min(data.segments - first);
            if count > 0 {
                regions.push(Region { name, first, count });
            }
            first += count;
        }
        // Two bars for a tick, one tick for the end, and the composer counts in fours.
        let all = (2 * (data.segments + 1)).next_multiple_of(4);
        let mut bars = vec![8, 16, 24, 20];
        bars.push(all - bars.iter().sum::<u32>());
        Self {
            data,
            regions,
            bars,
        }
    }

    /// The beat at which the tick with this number falls, from 0.
    fn at(&self, tick: u32) -> f64 {
        TICK * f64::from(tick)
    }

    /// Beats for so many hours.
    fn beats(&self, hours: f64) -> f64 {
        TICK * hours / self.data.human_period_h
    }

    /// Where the last chord begins: the clock no longer counts.
    fn last(&self) -> f64 {
        4.0 * f64::from(self.bars.iter().sum::<u32>()) - TICK
    }

    /// The region of a segment, by its number in the list, and which of its segments it is, from 0.
    fn place(&self, segment: u32) -> (usize, u32) {
        let r = self.regions.partition_point(|r| r.first <= segment) - 1;
        (r, segment - self.regions[r].first)
    }

    fn start_of(&self, region: usize) -> f64 {
        self.at(self.regions[region].first)
    }

    /// Where the mouse's clock is heard: through the neck at the longest period that was measured, through the chest at the
    /// shortest, and through the loins and the sacrum in the middle between them.
    fn stretches(&self) -> [Stretch; 3] {
        let [short, long] = self.data.mouse_period_h;
        let stretch = |from, to, period_h| Stretch { from, to, period_h };
        [
            stretch(1, 2, long),
            stretch(2, 3, short),
            stretch(3, 5, 0.5 * (short + long)),
        ]
    }

    /// The strokes of the mouse's clock in a stretch. In each it is started anew, together with the human one.
    fn strokes(&self, s: &Stretch) -> Vec<Stroke> {
        let (start, end) = (self.start_of(s.from), self.start_of(s.to));
        let every = self.beats(s.period_h);
        (0..)
            .map(|i| start + every * f64::from(i))
            .take_while(|beat| *beat <= end - 1e-6)
            .map(|beat| {
                let ticks = beat / TICK;
                Stroke {
                    beat,
                    period_h: s.period_h,
                    meets: (ticks - ticks.round()).abs() < 1e-9,
                }
            })
            .collect()
    }

    /// All strokes of the mouse's clock.
    fn mouse(&self) -> Vec<Stroke> {
        let stretches = self.stretches();
        stretches.iter().flat_map(|s| self.strokes(s)).collect()
    }

    /// How often the two clocks meet inside a stretch, in words.
    fn meetings(&self, s: &Stretch) -> String {
        let met = self.strokes(s).into_iter().filter(|s| s.meets);
        let mut met = met.map(|s| (s.beat / TICK).round() as u32);
        match (met.next(), met.next()) {
            (Some(one), Some(two)) if two == one + 1 => "they meet at every tick".to_owned(),
            (Some(one), Some(two)) => format!("they meet at every {} tick", nth(two - one)),
            _ => "they begin together and do not meet again before it is started anew".to_owned(),
        }
    }

    /// How the pace of the mouse's clock compares with that of the human one in a stretch, in words.
    fn pace(&self, s: &Stretch) -> String {
        let ratio = self.data.human_period_h / s.period_h;
        let whole = ratio.round();
        let exact = (ratio - whole).abs() < 1e-9;
        match () {
            () if exact && whole == 1.0 => "exactly as often as the human one".to_owned(),
            () if exact && whole == 2.0 => "exactly twice as often as the human one".to_owned(),
            () if exact => format!("exactly {whole} times as often as the human one"),
            () if (ratio - 1.0).abs() < 0.05 => "about as often as the human one".to_owned(),
            () if ratio > 1.0 => {
                format!("about {} times as often as the human one", tidy(ratio, 1))
            }
            () => "more seldom than the human one".to_owned(),
        }
    }

    /// The track in words for numbers of somebody's own, for which the usual words are not true.
    fn in_words(&self) -> String {
        let counts: Vec<String> = self.regions.iter().map(|r| r.count.to_string()).collect();
        let [short, long] = self.data.mouse_period_h;
        let both = if short < long {
            format!("{} to {}", tidy(short, 2), hours_of(long))
        } else {
            hours_of(long)
        };
        format!(
            "In the cells from which the spine will be made a clock ticks, and with every tick one more segment is cut off, from the head down. The numbers of this piece were given by whoever made it and are no measurement: a tick every {}, {} segments, and beside it, from the neck to the sacrum, a second clock with a tick every {}. Each tick of the first clock is two bars here, and with each one the pattern has one step more: {} in the regions from head to tail.",
            hours_of(self.data.human_period_h),
            self.data.segments,
            both,
            counts.join(", "),
        )
    }
}

/// The spine: its five-note ladder and where it stands.
struct Spine<'a> {
    clocks: &'a Clocks,
    /// How often the pattern is played in a tick.
    turns: u32,
    scale: Scale,
    home_hz: f64,
}

impl Spine<'_> {
    fn hz(&self, step: u32) -> Result<f64> {
        Ok(self.scale.note_hz(self.home_hz, i64::from(step))?)
    }

    fn why(&self, segment: u32) -> String {
        let (r, i) = self.clocks.place(segment);
        format!(
            "segment {} of {}, number {} of {}: step {} of the {} scale",
            segment + 1,
            self.clocks.data.segments,
            i + 1,
            self.clocks.regions[r].name,
            i + 1,
            self.scale.name.replace('-', " "),
        )
    }

    /// The new segment of every tick.
    fn segments(&self, strength: impl Fn(f64) -> f64) -> Result<Vec<Note>> {
        let many = f64::from(self.clocks.data.segments - 1);
        let one = |k: u32| {
            let beat = self.clocks.at(k);
            let (_, step) = self.clocks.place(k);
            let mut n = tone(
                self.hz(step)?,
                beat,
                6.0,
                0.72 * strength(beat),
                self.why(k),
            );
            n.pan = rounded(0.6 * (2.0 * f64::from(k) / many - 1.0));
            n.claim = Some(HUMAN_CLOCK.to_owned());
            Ok(n)
        };
        (0..self.clocks.data.segments).map(one).collect()
    }

    /// As many strokes as the region has `steps` so far, spread as evenly over `beats` as the places in a tick allow. The
    /// newest step is the strongest. `of` says which segments are counted.
    fn figure(
        &self,
        start: f64,
        (steps, of): (u32, &str),
        beats: f64,
        strength: f64,
        into: &mut Vec<Note>,
    ) -> Result<()> {
        let steps = steps.min(PLACES);
        let on = euclid(steps, PLACES, 0)?;
        let slots = on.iter().enumerate().filter(|(_, on)| **on);
        for (step, (slot, _)) in (0u32..).zip(slots) {
            let newest = step + 1 == steps;
            // The segment itself has just struck this very note.
            if newest && slot == 0 {
                continue;
            }
            let accent = if newest {
                1.25
            } else if slot % 4 == 0 {
                1.0
            } else {
                0.78
            };
            let beat = start + beats * slot as f64 / f64::from(PLACES);
            let why = format!(
                "stroke {} of {steps}, one for each segment of {of} (E({steps},{PLACES}))",
                step + 1
            );
            let mut n = tone(self.hz(step)?, beat, 1.5, 0.5 * strength * accent, why);
            n.pan = if step % 2 == 0 { -0.35 } else { 0.35 };
            n.claim = Some(SEGMENTS.to_owned());
            into.push(n);
        }
        Ok(())
    }

    /// The pattern that has one step more with every tick.
    fn pattern(&self, strength: impl Fn(f64) -> f64) -> Result<Vec<Note>> {
        let mut notes = Vec::new();
        let long = TICK / f64::from(self.turns);
        for k in 0..self.clocks.data.segments {
            let (r, step) = self.clocks.place(k);
            let of = format!("{} so far", self.clocks.regions[r].name);
            for turn in 0..self.turns {
                let start = self.clocks.at(k) + long * f64::from(turn);
                let much = strength(start);
                if much > 0.0 {
                    self.figure(start, (step + 1, &of), long, much, &mut notes)?;
                }
            }
        }
        Ok(notes)
    }

    /// What the region before had grown to, played on under the next one.
    fn memory(&self, regions: &[usize], strength: impl Fn(f64) -> f64) -> Result<Vec<Note>> {
        let mut notes = Vec::new();
        for &r in regions {
            let region = &self.clocks.regions[r];
            let before = &self.clocks.regions[r - 1];
            let of = format!("{}, the region before", before.name);
            for k in region.first..region.first + region.count {
                let (start, much) = (self.clocks.at(k), strength(self.clocks.at(k)));
                if much > 0.0 {
                    self.figure(start, (before.count, &of), TICK, much, &mut notes)?;
                }
            }
        }
        for n in &mut notes {
            *n = moved(n.clone(), -1);
            n.pan = -n.pan;
        }
        Ok(notes)
    }

    /// The whole spine once more from head to tail, within `beats` beats, and the home note.
    fn sweep(&self, start: f64, beats: f64, strength: f64) -> Result<Vec<Note>> {
        let all = self.clocks.data.segments;
        let mut notes = Vec::new();
        for k in 0..all {
            let x = f64::from(k) / f64::from(all);
            let (_, step) = self.clocks.place(k);
            let why = format!("all segments once more, from head to tail: {}", self.why(k));
            let velocity = strength * (0.3 + 0.35 * x);
            let mut n = tone(self.hz(step)?, start + beats * x, 1.5, velocity, why);
            n.pan = rounded(1.2 * x - 0.6);
            n.claim = Some(SEGMENTS.to_owned());
            notes.push(n);
        }
        let why = "the home note, after the last segment";
        notes.push(tone(
            2.0 * self.home_hz,
            start + beats,
            6.0,
            0.62 * strength,
            why.into(),
        ));
        Ok(notes)
    }

    /// The mouse's clock: one high note, and an octave higher where it meets the human clock.
    fn mouse(&self, octave: i32, strength: impl Fn(f64) -> f64) -> Result<Vec<Note>> {
        // The fifth of the scale, which every chord of the key can bear.
        let fifth = self
            .scale
            .steps
            .iter()
            .position(|s| (s.cents() - 702.0).abs() < 10.0);
        let hz = self.hz(fifth.unwrap_or(0) as u32)? * 2f64.powi(octave);
        let one = |s: Stroke| {
            let up = if s.meets { 2.0 } else { 1.0 };
            let with = if s.meets {
                "together with the human clock"
            } else {
                "alone"
            };
            let why = format!(
                "the mouse's clock, one tick every {}, {with}",
                hours_of(s.period_h)
            );
            let loud = if s.meets { 0.62 } else { 0.46 };
            let mut n = tone(hz * up, s.beat, 1.0, loud * strength(s.beat), why);
            n.pan = 0.45;
            n.claim = Some(MOUSE_CLOCK.to_owned());
            n
        };
        Ok(self.clocks.mouse().into_iter().map(one).collect())
    }
}

/// Chords whose voices enter one after the other, from below.
fn opening(from: &Composed, apart: f64, strength: impl Fn(f64) -> f64) -> Vec<Note> {
    let mut notes = Vec::new();
    for chord in from.chords().filter(|c| strength(c[0].beat) > 0.0) {
        for (i, n) in chord.iter().enumerate() {
            let late = if n.beat == 0.0 { 0.0 } else { apart * i as f64 };
            notes.push(like(n, n.beat + late, n.beats - late, strength(n.beat), ""));
        }
    }
    notes
}

/// The two highest voices of every chord again, higher and late, like light on it.
fn light(from: &Composed, strength: impl Fn(f64) -> f64) -> Vec<Note> {
    let mut notes = Vec::new();
    for chord in from.chords().filter(|c| strength(c[0].beat) > 0.0) {
        for (i, n) in chord[chord.len().saturating_sub(2)..].iter().enumerate() {
            let late = 1.5 + 1.2 * i as f64;
            let up = if n.hz.unwrap_or(0.0) < 380.0 { 2 } else { 1 };
            let n = like(n, n.beat + late, n.beats - late, strength(n.beat), "light");
            notes.push(moved(n, up));
        }
    }
    notes
}

/// Long glass chords, single bells, a flute; drums only as a soft pulse while the chest grows.
fn ambient(from: &Composed, spine: &Spine) -> Result<(Vec<Written>, Ensemble)> {
    let c = spine.clocks;
    let [neck, chest, loins, sacrum, tail] = [1, 2, 3, 4, 5].map(|r| c.start_of(r));
    let last = c.last();
    let grow = move |b: f64| {
        along(
            b,
            &[
                (0.0, 0.8),
                (neck, 0.9),
                (chest, 0.95),
                (loins - 1.0, 1.2),
                (loins, 0.85),
                (tail, 0.75),
                (last, 0.7),
            ],
        )
    };
    let parts: Vec<Written> = vec![
        ("glass", Role::Pad, opening(from, 0.5, grow)),
        (
            "choir",
            Role::Pad,
            opening(from, 0.25, |b| {
                if inside(b, chest, sacrum) {
                    along(b, &[(chest, 0.45), (loins - 1.0, 1.1), (loins, 0.6)])
                } else {
                    0.0
                }
            }),
        ),
        (
            "light",
            Role::Texture,
            light(from, |b| {
                if inside(b, neck + 32.0, tail) {
                    0.9 * grow(b)
                } else {
                    0.0
                }
            }),
        ),
        (
            "deep",
            Role::Bass,
            from.held("bass", 0, |b| if b < neck { 0.0 } else { grow(b) }),
        ),
        (
            "flute",
            Role::Lead,
            from.sung(-1, |b| if b >= neck { 1.0 } else { 0.0 }),
        ),
        // Where the flute rests, a few high notes of the chord answer it.
        (
            "answer",
            Role::Bell,
            from.held("bells", -1, |b| {
                if inside(b, neck, tail) && from.rests(b) {
                    1.0
                } else {
                    0.0
                }
            }),
        ),
        ("segments", Role::Bell, spine.segments(|_| 1.0)?),
        ("pattern", Role::Pluck, spine.pattern(grow)?),
        (
            "memory",
            Role::Pluck,
            spine.memory(&[1, 2, 3], |b| {
                if b >= loins {
                    along(b, &[(loins, 0.7), (loins + 24.0, 0.0)])
                } else {
                    0.7 * grow(b)
                }
            })?,
        ),
        ("mouse", Role::Bell, spine.mouse(1, grow)?),
        ("sweep", Role::Pluck, spine.sweep(last + 1.0, 5.0, 1.0)?),
        (
            "drums",
            Role::Drums,
            from.drums(|d, b| {
                let much = along(
                    b,
                    &[
                        (chest + 32.0, 0.5),
                        (loins - 1.0, 1.1),
                        (loins, 0.55),
                        (sacrum, 0.4),
                    ],
                );
                let d = if d == Drum::Ride { Drum::Shaker } else { d };
                inside(b, chest + 32.0, sacrum).then_some((d, much))
            }),
        ),
    ];
    let slow = |seconds, lift, db| Motion::Slow { seconds, lift, db };
    let band = Ensemble {
        room: Room {
            seconds: 6.0,
            soft_hz: 5200.0,
            before_s: 0.03,
            share: 1.0,
        },
        echo: Echo {
            beats: 1.5,
            feedback: 0.42,
            level: 0.5,
        },
        bed: Some(Bed {
            level: 0.12,
            colour: 0.7,
            waves: 0.8,
        }),
        fades: Fades {
            in_s: 0.05,
            out_s: 6.0,
        },
        tail_s: 7.0,
        ..Ensemble::new([
            (
                "glass",
                Player {
                    room: 0.45,
                    spread: 0.25,
                    motion: slow(41.0, 0.14, 1.5),
                    attack_s: Some(1.4),
                    release_s: Some(4.0),
                    ..player(Voice::Glass, -16.5)
                },
            ),
            (
                "choir",
                Player {
                    room: 0.5,
                    spread: 0.3,
                    attack_s: Some(1.8),
                    release_s: Some(3.5),
                    ..player(Voice::Choir, -17.0)
                },
            ),
            (
                "light",
                Player {
                    room: 0.8,
                    motion: slow(53.0, 0.2, 3.0),
                    ..player(Voice::Shimmer, -20.0)
                },
            ),
            (
                "deep",
                Player {
                    room: 0.15,
                    ..player(Voice::Deep, -15.0)
                },
            ),
            (
                "flute",
                Player {
                    room: 0.6,
                    echo: 0.3,
                    bright: 0.45,
                    ..player(Voice::Flute, -8.5)
                },
            ),
            (
                "answer",
                Player {
                    room: 0.6,
                    echo: 0.4,
                    loose_ms: 12.0,
                    ..player(Voice::FeltPiano, -3.0)
                },
            ),
            (
                "segments",
                Player {
                    room: 0.6,
                    echo: 0.25,
                    ..player(Voice::Bell, -8.5)
                },
            ),
            (
                "pattern",
                Player {
                    room: 0.4,
                    echo: 0.22,
                    ..player(Voice::Kalimba, -6.0)
                },
            ),
            (
                "memory",
                Player {
                    room: 0.45,
                    echo: 0.15,
                    ..player(Voice::Harp, -10.5)
                },
            ),
            (
                "mouse",
                Player {
                    room: 0.6,
                    echo: 0.3,
                    ..player(Voice::MusicBox, -7.0)
                },
            ),
            (
                "sweep",
                Player {
                    room: 0.5,
                    echo: 0.2,
                    ..player(Voice::Harp, -14.0)
                },
            ),
            (
                "drums",
                Player {
                    room: 0.3,
                    loose_ms: 6.0,
                    soft_hz: Some([1500.0, 4500.0]),
                    ..player(Voice::Kit, 4.0)
                },
            ),
        ])
    };
    Ok((parts, band))
}

/// An electric piano, a round bass and a lazy beat; the spine on a kalimba.
fn lofi(from: &Composed, spine: &Spine) -> Result<(Vec<Written>, Ensemble)> {
    let c = spine.clocks;
    let [neck, chest, loins, sacrum, tail] = [1, 2, 3, 4, 5].map(|r| c.start_of(r));
    let last = c.last();
    let chords = |start: f64| {
        let bar = (start / 4.0) as usize;
        let busy = if start < neck || start >= tail {
            0
        } else if inside(start, chest, loins) {
            2
        } else {
            1
        };
        if start >= last {
            LAZY[0]
        } else if bar % 4 == 3 {
            LAZY[busy + 1]
        } else {
            LAZY[busy]
        }
    };
    let parts: Vec<Written> = vec![
        ("keys", Role::Pad, struck(from, 0.014, chords)),
        (
            "strings",
            Role::Pad,
            from.held("pad", 0, |b| {
                if inside(b, chest, loins) {
                    1.0
                } else if inside(b, loins, tail) {
                    0.7
                } else {
                    0.0
                }
            }),
        ),
        (
            "bass",
            Role::Bass,
            from.held("bass", 0, |b| if b < neck { 0.0 } else { 1.0 }),
        ),
        (
            "pipe",
            Role::Lead,
            from.sung(-1, |b| if b >= neck { 1.0 } else { 0.0 }),
        ),
        ("segments", Role::Bell, spine.segments(|_| 1.0)?),
        ("pattern", Role::Pluck, spine.pattern(|_| 1.0)?),
        ("mouse", Role::Bell, spine.mouse(1, |_| 1.0)?),
        ("sweep", Role::Pluck, spine.sweep(last + 1.0, 5.0, 1.0)?),
        (
            "drums",
            Role::Drums,
            from.drums(|d, b| {
                // No beat before the neck; for one tick after the chest it holds its breath; none in the last bars.
                let on = inside(b, neck, loins) || inside(b, loins + TICK, last - TICK);
                let soft = if inside(b, sacrum, last) { 0.8 } else { 1.0 };
                match d {
                    Drum::Crash => None,
                    Drum::Kick | Drum::Snare => on.then_some((d, soft)),
                    _ => on.then_some((d, 0.8 * soft)),
                }
            }),
        ),
    ];
    let band = Ensemble {
        room: Room {
            seconds: 1.8,
            soft_hz: 4200.0,
            before_s: 0.012,
            share: 1.0,
        },
        echo: Echo {
            beats: 0.75,
            feedback: 0.32,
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
            out_s: 4.0,
        },
        tail_s: 5.0,
        ..Ensemble::new([
            (
                "keys",
                Player {
                    room: 0.3,
                    spread: 0.6,
                    release_s: Some(0.5),
                    loose_ms: 9.0,
                    soft_hz: Some([1100.0, 4200.0]),
                    motion: Motion::TREMOLO,
                    ..player(Voice::ElectricPiano, -11.0)
                },
            ),
            (
                "strings",
                Player {
                    room: 0.3,
                    spread: 0.3,
                    ..player(Voice::Strings, -21.0)
                },
            ),
            (
                "bass",
                Player {
                    room: 0.03,
                    loose_ms: 6.0,
                    ..player(Voice::PluckedBass, -11.5)
                },
            ),
            (
                "pipe",
                Player {
                    room: 0.38,
                    echo: 0.22,
                    loose_ms: 12.0,
                    ..player(Voice::Pipe, -9.5)
                },
            ),
            (
                "segments",
                Player {
                    room: 0.4,
                    echo: 0.2,
                    ..player(Voice::MusicBox, -9.5)
                },
            ),
            (
                "pattern",
                Player {
                    room: 0.35,
                    echo: 0.2,
                    soft_hz: Some([900.0, 4000.0]),
                    ..player(Voice::Kalimba, -7.0)
                },
            ),
            (
                "mouse",
                Player {
                    room: 0.4,
                    echo: 0.3,
                    ..player(Voice::Bell, -9.0)
                },
            ),
            (
                "sweep",
                Player {
                    room: 0.35,
                    echo: 0.2,
                    ..player(Voice::Harp, -14.0)
                },
            ),
            (
                "drums",
                Player {
                    room: 0.12,
                    loose_ms: 5.0,
                    soft_hz: Some([2200.0, 6000.0]),
                    ..player(Voice::Kit, 3.5)
                },
            ),
        ])
    };
    Ok((parts, band))
}

/// A straight beat, a bass between its strokes and marimbas that fill up with every tick.
fn electronic(from: &Composed, spine: &Spine) -> Result<(Vec<Written>, Ensemble)> {
    let c = spine.clocks;
    let [neck, chest, loins, sacrum, tail] = [1, 2, 3, 4, 5].map(|r| c.start_of(r));
    let last = c.last();
    let mut drums = from.drums(|d, b| {
        let soft = match d {
            Drum::Kick => 0.95,
            Drum::Clap | Drum::Snare => 0.6,
            Drum::Crash => 0.35,
            _ => 0.75,
        };
        let on = inside(b, neck, loins) || inside(b, loins + TICK, tail);
        on.then_some((d, soft))
    });
    // The head has nothing but an even tick, eight to a segment.
    for b in 0..neck as u32 {
        drums.push(hit(
            Drum::Rim,
            f64::from(b),
            if b % 8 == 0 { 0.34 } else { 0.2 },
            "an even tick, eight to a segment",
        ));
    }
    let parts: Vec<Written> = vec![
        (
            "glass",
            Role::Pad,
            opening(
                from,
                0.0,
                |b| if inside(b, chest, loins) { 0.9 } else { 1.0 },
            ),
        ),
        (
            "strings",
            Role::Pad,
            from.held("pad", 1, |b| {
                if inside(b, chest + 32.0, loins) {
                    0.8
                } else {
                    0.0
                }
            }),
        ),
        (
            "bass",
            Role::Bass,
            from.held("bass", 0, |b| {
                if inside(b, neck, loins) || inside(b, loins + TICK, tail) || b >= last {
                    1.0
                } else {
                    0.0
                }
            }),
        ),
        (
            "whistle",
            Role::Lead,
            from.sung(-1, |b| if b >= neck { 1.0 } else { 0.0 }),
        ),
        (
            "plucks",
            Role::Pluck,
            from.held("bells", 0, |b| {
                if inside(b, neck + 32.0, loins) {
                    along(b, &[(neck + 32.0, 0.6), (loins, 1.1)])
                } else if inside(b, loins + TICK, tail) {
                    0.8
                } else {
                    0.0
                }
            }),
        ),
        ("segments", Role::Bell, spine.segments(|_| 1.0)?),
        (
            "pattern",
            Role::Pluck,
            spine.pattern(|b| if b >= sacrum { 0.8 } else { 1.0 })?,
        ),
        ("mouse", Role::Bell, spine.mouse(1, |_| 1.0)?),
        ("sweep", Role::Pluck, spine.sweep(last, 6.0, 1.0)?),
        ("drums", Role::Drums, drums),
    ];
    let band = Ensemble {
        room: Room {
            seconds: 2.6,
            soft_hz: 5600.0,
            before_s: 0.02,
            share: 1.0,
        },
        echo: Echo {
            beats: 0.75,
            feedback: 0.4,
            level: 0.55,
        },
        fades: Fades {
            in_s: 0.02,
            out_s: 5.0,
        },
        tail_s: 6.0,
        ..Ensemble::new([
            (
                "glass",
                Player {
                    room: 0.4,
                    spread: 0.35,
                    attack_s: Some(0.6),
                    release_s: Some(1.6),
                    ..player(Voice::Glass, -15.0)
                },
            ),
            (
                "strings",
                Player {
                    room: 0.4,
                    spread: 0.3,
                    attack_s: Some(0.8),
                    release_s: Some(1.4),
                    ..player(Voice::Strings, -16.0)
                },
            ),
            (
                "bass",
                Player {
                    room: 0.02,
                    bright: 0.65,
                    ..player(Voice::PluckedBass, -14.0)
                },
            ),
            (
                "whistle",
                Player {
                    room: 0.35,
                    echo: 0.28,
                    ..player(Voice::Flute, -8.5)
                },
            ),
            (
                "plucks",
                Player {
                    room: 0.2,
                    echo: 0.3,
                    spread: 0.7,
                    release_s: Some(0.12),
                    ..player(Voice::Guitar, -13.0)
                },
            ),
            (
                "segments",
                Player {
                    room: 0.45,
                    echo: 0.3,
                    ..player(Voice::Bell, -7.5)
                },
            ),
            (
                "pattern",
                Player {
                    room: 0.22,
                    echo: 0.2,
                    bright: 0.6,
                    ..player(Voice::Marimba, -6.0)
                },
            ),
            (
                "mouse",
                Player {
                    room: 0.4,
                    echo: 0.35,
                    ..player(Voice::Kalimba, -8.0)
                },
            ),
            (
                "sweep",
                Player {
                    room: 0.4,
                    echo: 0.3,
                    ..player(Voice::Marimba, -11.0)
                },
            ),
            (
                "drums",
                Player {
                    room: 0.08,
                    soft_hz: Some([3200.0, 9000.0]),
                    ..player(Voice::Kit, 1.5)
                },
            ),
        ])
    };
    Ok((parts, band))
}

/// Writes the parts of a version and gives it its band.
type Arrange = fn(&Composed, &Spine) -> Result<(Vec<Written>, Ensemble)>;
const ARRANGE: [Arrange; 3] = [ambient, lofi, electronic];

/// Composes a version of the track from its data.
pub(crate) fn compose(version: usize, data: ClockData, seed: u64) -> Result<Draft> {
    data.check()?;
    let v = &VERSIONS[version];
    let clocks = Clocks::new(data);
    let spec = Spec {
        key: Some(v.key.to_owned()),
        mode: Some(v.mode.to_owned()),
        tuning: Some(v.tuning),
        bars: Some(clocks.bars.iter().sum()),
        section_bars: Some(clocks.bars.clone()),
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
    let spine = Spine {
        clocks: &clocks,
        turns: v.turns,
        scale: Scale::named(v.ladder, v.tuning)?,
        home_hz: from.tonic_hz() * 2f64.powi(v.octave),
    };
    let (parts, band) = ARRANGE[version](&from, &spine)?;
    // One tick is eight beats, and it lasts its hours divided by the factor.
    let bpm = 60.0 * TICK * v.factor / (3600.0 * data.human_period_h);
    let hours = |beat: f64| beat / TICK * data.human_period_h;

    let mut told = Vec::new();
    for k in 0..data.segments {
        let (_, step) = clocks.place(k);
        told.push(Told {
            part: "segments",
            beat: clocks.at(k),
            at: hours(clocks.at(k)),
            values: vec![("segment", f64::from(k + 1)), ("step", f64::from(step + 1))],
            source: "human-clock",
        });
    }
    for s in clocks.mouse() {
        told.push(Told {
            part: "mouse",
            beat: s.beat,
            at: hours(s.beat),
            values: vec![
                ("period", s.period_h),
                ("meets", f64::from(u8::from(s.meets))),
            ],
            source: "mouse-clock",
        });
    }

    // Claims stand beside measured numbers only: those of somebody's own have none.
    let measured = data.is_measured();
    let claimed = |claim: &str| measured.then(|| claim.to_owned());
    let second = |beat: f64| beat * 60.0 / bpm;
    let mark = |beat: f64, short: &str, text: &str| Mark::new(second(beat), short, text);
    let stretches = clocks.stretches();
    let [short, long] = data.mouse_period_h;
    let mut marks = Vec::new();
    for (r, region) in clocks.regions.iter().enumerate() {
        let (first, until) = (region.first + 1, region.first + region.count);
        let segments = if first == until {
            format!("Segment {first}: {}", region.name)
        } else {
            format!("Segments {first} to {until}: {}", region.name)
        };
        // The mouse's clock is told with the first of its strokes that is heard, or that keeps another period.
        let more = match stretches.iter().find(|s| s.from == r) {
            None => "One more with every tick of the clock.".to_owned(),
            Some(s) => {
                let (hours, meet) = (hours_of(s.period_h), clocks.meetings(s));
                if r == 1 {
                    let kind = if long < data.human_period_h {
                        "second, faster"
                    } else if short > data.human_period_h {
                        "second, slower"
                    } else {
                        "second"
                    };
                    format!(
                        "A {kind} clock joins in, the mouse's: a tick every {hours}, against every {} of the human one; {meet}.",
                        tidy(data.human_period_h, 2)
                    )
                } else {
                    format!("The mouse's clock ticks every {hours} now; {meet}.")
                }
            }
        };
        marks.push(Mark {
            claim: claimed(SEGMENTS),
            value: Some(f64::from(first)),
            ..mark(
                clocks.start_of(r),
                &segments,
                &format!("{segments}. {more}"),
            )
        });
    }
    let all = data.segments;
    marks.push(mark(
        clocks.last(),
        &format!("All {all} once more"),
        &format!("The count is complete: all {all} segments once more, from head to tail."),
    ));
    let counts = (0..all).map(|k| Label {
        t: second(clocks.at(k)),
        text: format!("Segment {} of {all}", k + 1),
    });
    let counts = counts
        .filter(|c| marks.iter().all(|m| m.t != c.t))
        .collect();

    let end = second(from.end()) + band.tail_s;
    let place = |r: usize| second(clocks.start_of(r));
    let tail = clocks.regions[5].count;
    let slowest = if short < long { " at its slowest" } else { "" };
    let longest = if tail < 12 { ", the longest climb" } else { "" };
    let last = match tail {
        1 => "The last one".to_owned(),
        n => format!("The last {}", in_letters(n)),
    };
    let movements = vec![
        Movement::new(
            "The head",
            "ladder",
            0.0,
            place(1),
            "The clock begins. The ladder has a rung for each segment of the back of the head: with every tick one more lights up and stays lit, and the pattern climbs one step higher.",
        ),
        Movement::new(
            "The neck",
            "orbit",
            place(1),
            place(2),
            &format!(
                "Eight segments. The mouse's clock joins in{slowest}; the points stand in line when both tick together."
            ),
        ),
        Movement::new(
            "The chest",
            "ladder",
            place(2),
            place(3),
            &format!(
                "Twelve segments{longest}. The ladder has a rung for each: with every tick one more lights up and stays lit, and the pattern climbs up to it."
            ),
        ),
        Movement::new(
            "The loins and the sacrum",
            "orbit",
            place(3),
            place(5),
            &format!(
                "Five and five. The mouse's clock now ticks {}.",
                clocks.pace(&stretches[2])
            ),
        ),
        Movement::new(
            "The tail bone",
            "rain",
            place(5),
            end,
            &format!(
                "{last}, and then the whole spine once more. The segments, the pattern, the tune and the bass fall as light on water; the rest of the music is heard and not drawn."
            ),
        ),
    ];
    let facts = vec![
        Fact::Measured(HUMAN_CLOCK, "human-clock"),
        Fact::Measured(MOUSE_CLOCK, "mouse-clock"),
        Fact::Segments,
    ];
    if parts
        .iter()
        .any(|(_, _, notes)| notes.iter().any(|n| n.beat >= from.end()))
    {
        return Err(AlbumError::other(
            "the clock",
            "a note would begin after the end",
        ));
    }
    let mut parts = finished(parts);
    let behind = behind(&parts);
    if !measured {
        for n in parts.iter_mut().flat_map(|p| &mut p.notes) {
            n.claim = None;
        }
    }
    Ok(Draft {
        tempo: vec![(0.0, bpm)],
        length_beats: from.end(),
        parts,
        spec,
        composer: from.0.made_by.version.clone(),
        band,
        told,
        marks,
        counts,
        movements,
        facts,
        behind,
        about: (!measured).then(|| clocks.in_words()),
        factor: v.factor,
    })
}

/// A small number in letters, as it stands in a sentence.
fn in_letters(n: u32) -> String {
    const NAMES: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    let name = NAMES.get(n as usize);
    name.map_or_else(|| n.to_string(), |name| (*name).to_owned())
}

/// `hour`, `2.5 hours`: what comes after "every".
fn hours_of(h: f64) -> String {
    match tidy(h, 2).as_str() {
        "1" => "hour".to_owned(),
        many => format!("{many} hours"),
    }
}

/// Second, third, fourth ...
fn nth(n: u32) -> String {
    match n {
        2 => "second".to_owned(),
        3 => "third".to_owned(),
        n => format!("{n}th"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_regions_add_up_and_the_clocks_meet_as_they_must() {
        let clocks = Clocks::new(ClockData::measured().unwrap());
        let counts: Vec<u32> = clocks.regions.iter().map(|r| r.count).collect();
        assert_eq!(counts, [4, 8, 12, 5, 5, 5]);
        assert_eq!(clocks.bars, [8, 16, 24, 20, 12]);
        // Three hours meet five at every third tick, two hours at every second, two and a half at each.
        let met: Vec<f64> = clocks
            .mouse()
            .iter()
            .filter(|s| s.meets)
            .map(|s| s.beat / TICK)
            .collect();
        let neck = [4.0, 7.0, 10.0];
        let chest = [12.0, 14.0, 16.0, 18.0, 20.0, 22.0];
        let rest: Vec<f64> = (24..34).map(f64::from).collect();
        assert_eq!(met, [&neck[..], &chest[..], &rest[..]].concat());
    }
}
