// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The pictures: for every movement a `visuals-piece@1`, which visuals-core draws, and all the notes of a piece with where
//! they come from.

use crate::album::{Composition, Music, Piece};
use crate::track::Track;
use crate::{AlbumError, Result, genesis, within};
use biological_harmony::{Note, Part};
use serde_json::{Value, json};

/// Who made the music and the films.
pub(crate) const AUTHOR: &str = "Chethan Dandebala Venkatarama";
/// The licence of the music, the films, the scores and the manifests.
pub(crate) const LICENCE: &str = "CC-BY-4.0";
/// The seconds after its end for which a picture still knows the notes: they are seen before they sound.
const AHEAD_S: f64 = 4.0;

/// The seconds for which the title card of a film is seen before the sound begins.
pub const CARD_S: f64 = 7.0;
/// The seconds for which the title of a short lies over its first moments: a clip that begins with silence is passed by.
pub const SHORT_CARD_S: f64 = 5.0;
/// How strong a rung of the ladder shines on once its segment is counted.
const COUNTED: f64 = 0.12;
/// The longest time in seconds for which a label is seen in a picture, unless it says a number that still holds.
const LABEL_S: f64 = 10.0;

/// The scenes of visuals-core in which a track can be drawn.
fn scenes(track: Track) -> &'static [&'static str] {
    match track {
        Track::Genesis => &["field", "rings", "cells", "pulse"],
        Track::Clock => &["ladder", "orbit", "rain"],
        Track::Heartbeat => &["field", "pulse", "rain"],
    }
}

/// Which parts a scene of tracks 2 and 3 shows, and the names they have in it. The others are heard and not drawn.
fn shown(track: Track, scene: &str) -> &'static [(&'static str, &'static str)] {
    match (track, scene) {
        (Track::Clock, "ladder") => &[("segments", "segments"), ("pattern", "pattern")],
        (Track::Clock, "orbit") => &[
            ("segments", "the human clock"),
            ("mouse", "the mouse's clock"),
            ("pattern", "the pattern"),
        ],
        (Track::Clock, _) => &[
            ("segments", "segments"),
            ("pattern", "pattern"),
            ("sweep", "all of them"),
            ("mouse", "mouse"),
            ("flute", "tune"),
            ("pipe", "tune"),
            ("whistle", "tune"),
            ("deep", "bass"),
            ("bass", "bass"),
        ],
        (_, "field") => &[
            ("strings", "strings"),
            ("piano", "piano"),
            ("keys", "piano"),
        ],
        (_, "pulse") => &[("heart", "heart"), ("harp", "harp"), ("guitar", "guitar")],
        _ => &[
            ("harp", "harp"),
            ("guitar", "guitar"),
            ("heart", "heart"),
            ("tune", "tune"),
            ("voice", "voice"),
            ("high", "tune"),
            ("deep", "bass"),
            ("bass", "bass"),
        ],
    }
}

/// The sentence about the picture. It has to be true of what is shown. `measured`: whether the numbers are those that were
/// measured.
fn note(track: Track, scene: &str, measured: bool) -> &'static str {
    match (track, scene) {
        _ if !measured => {
            "Artistic visualisation of numbers that were given by whoever made this piece"
        }
        (Track::Genesis, "field") => {
            "Artistic visualisation; the beat rates are drawn between two measured medians"
        }
        (Track::Genesis, "rings") => {
            "Artistic visualisation of a model; nobody measured these spikes"
        }
        (Track::Genesis, "cells") => {
            "Artistic visualisation; up to 8 cells at measured times, the later ones assumed"
        }
        (Track::Genesis, _) => "Artistic visualisation driven by real timing data",
        (Track::Clock, "ladder" | "orbit") => "Artistic visualisation driven by real timing data",
        (Track::Heartbeat, "pulse") => {
            "Artistic visualisation; the heart follows measured weekly medians"
        }
        (Track::Heartbeat, "field") => "Artistic visualisation of composed music",
        (Track::Clock, _) => {
            "Artistic visualisation; the clocks keep measured time, the tune is composed"
        }
        (Track::Heartbeat, _) => {
            "Artistic visualisation; the heart follows measured weekly medians, the tune is composed"
        }
    }
}

fn event(n: &Note, t: f64, dur: f64, part: &str) -> Value {
    let mut e = json!({ "t": t, "dur": dur, "level": n.velocity, "pan": n.pan, "part": part, "kind": if n.drum.is_some() { "drum" } else { "note" } });
    let mut put = |name: &str, value: Option<Value>| {
        if let Some(value) = value {
            e[name] = value;
        }
    };
    put("hz", n.hz.map(|x| json!(x)));
    put("drum", n.drum.map(|d| json!(d)));
    put("claim", n.claim.as_ref().map(|c| json!(c)));
    put("why", n.why.as_ref().map(|w| json!(w)));
    e
}

impl Composition {
    /// Its notes as events of these parts, in the order of time; all parts under their own names if none are named.
    fn events(&self, parts: Option<&[(&str, &str)]>) -> Result<Vec<Value>> {
        let mut events = Vec::new();
        for part in &self.score.parts {
            let name = match parts {
                None => part.name.as_str(),
                Some(names) => match names.iter().find(|(from, _)| *from == part.name) {
                    Some((_, name)) => name,
                    None => continue,
                },
            };
            let kept: Vec<&Note> = beats_of(part).collect();
            let ends = kept
                .iter()
                .flat_map(|n| [n.beat, n.beat + n.beats])
                .collect::<Vec<_>>();
            let times = self.score.seconds_of(&ends)?;
            events.extend(
                kept.iter()
                    .zip(times.chunks_exact(2))
                    .map(|(n, t)| event(n, t[0], t[1] - t[0], name)),
            );
        }
        events.sort_by(|a, b| second(a).total_cmp(&second(b)));
        Ok(events)
    }

    /// The segments that are counted, each from its tick to the end of its region: so long its rung of the ladder shines on.
    fn counted(&self) -> Result<Vec<Value>> {
        let segments = self.score.parts.iter().find(|p| p.name == "segments");
        let notes = segments.map_or(&[][..], |p| &p.notes);
        let mut beats: Vec<f64> = notes.iter().map(|n| n.beat).collect();
        beats.push(self.score.length_beats);
        let times = self.score.seconds_of(&beats)?;
        // A region begins where the notes begin from the bottom again.
        let bottom = notes.first().and_then(|n| n.hz);
        let until = |k: usize| {
            let next = (k + 1..notes.len()).find(|i| notes[*i].hz == bottom);
            times[next.unwrap_or(notes.len())]
        };
        let one = |(k, n): (usize, &Note)| {
            let mut e = event(n, times[k], until(k) - times[k], "counted");
            e["level"] = json!(COUNTED);
            e
        };
        Ok(notes.iter().enumerate().map(one).collect())
    }
}

/// The notes of a part; of the two sounds of a heartbeat only the first one, which is the beat: the second belongs to it.
pub(crate) fn beats_of(part: &Part) -> impl Iterator<Item = &Note> {
    let heart = part.name == "heart";
    part.notes
        .iter()
        .filter(move |n| !heart || n.claim.is_some())
}

fn second(e: &Value) -> f64 {
    e["t"].as_f64().unwrap_or(0.0)
}

impl Piece {
    /// Every note of the piece in the order of time, as events of visuals-core: when it sounds, how long, its pitch, its
    /// part, and in `why` and `claim` where it comes from.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// let events = compose(&Request::new(Track::Clock))?.events()?;
    /// let segment = events.iter().find(|e| e["part"] == "segments").unwrap();
    /// assert_eq!(segment["claim"], "bio:HUMAN-SEGMENTATION-CLOCK-PERIOD");
    /// assert!(segment["why"].as_str().unwrap().starts_with("segment 1 of 39"));
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn events(&self) -> Result<Vec<Value>> {
        match &self.music {
            Music::Released(piece) => genesis::events(piece),
            Music::Composed(c) => c.events(None),
        }
    }

    /// The picture of every movement, as `visuals-piece@1`. Second 0 of each is the beginning of its movement; the
    /// first one brings the title card, which says for the whole piece what will be heard.
    pub fn pictures(&self) -> Result<Vec<Value>> {
        self.pictures_on(|s| s)
    }

    /// The same with every border between two movements moved by `on`, such as onto a frame of a film.
    pub fn pictures_on(&self, on: impl Fn(f64) -> f64) -> Result<Vec<Value>> {
        let whole = self.seconds();
        let one = |(i, m): (usize, &crate::Movement)| {
            let end = self.movements().get(i + 1).map_or(whole, |n| n.start_s);
            let (from, to) = (on(m.start_s), on(end).min(whole));
            if i == 0 {
                return self.drawn(from, to, m.scene, self.notice(0.0, whole));
            }
            let mut picture = self.drawn(from, to, m.scene, None)?;
            picture["card"] = json!(0);
            Ok(picture)
        };
        self.movements().iter().enumerate().map(one).collect()
    }

    /// The picture of a stretch of the piece in one scene. Its second 0 is `from_s`. The scenes are `field`, `rings`, `cells`
    /// and `pulse` for Genesis, `ladder`, `orbit` and `rain` for the clock, `field`, `pulse` and `rain` for the heartbeat.
    pub fn picture(&self, from_s: f64, to_s: f64, scene: &str) -> Result<Value> {
        self.drawn(from_s, to_s, scene, self.notice(from_s, to_s))
    }

    /// What the title card of a stretch says beside the time: that a heartbeat will be heard in it, where one will be, or what
    /// to listen for.
    fn notice(&self, from_s: f64, to_s: f64) -> Option<&'static str> {
        let (track, start) = (self.track(), |i: usize| self.movements()[i].start_s);
        let card = track.about().card;
        match track {
            Track::Clock => Some(card),
            Track::Heartbeat => (to_s > start(1)).then_some(card),
            Track::Genesis if to_s > start(3) => Some(card),
            Track::Genesis => (self.scene_at(0.5 * (from_s + to_s)) == "cells")
                .then_some("With each new cell the chord has one more note."),
        }
    }

    fn drawn(&self, from_s: f64, to_s: f64, scene: &str, notice: Option<&str>) -> Result<Value> {
        self.stretch(from_s, to_s)?;
        let track = self.track();
        if !scenes(track).contains(&scene) {
            return Err(AlbumError::new(
                "the scene",
                format!("{} for {}", scenes(track).join(", "), track.as_str()),
                format!("{scene:?}"),
            ));
        }
        let mut events: Vec<Value> = match &self.music {
            Music::Released(piece) => {
                let wanted = |part: &str| match scene {
                    "field" => part == "sperm voices",
                    "rings" => part == "calcium spikes",
                    "cells" => part.ends_with("-cell stage"),
                    _ => part == "embryo heartbeat",
                };
                let all = genesis::events(piece)?;
                all.into_iter()
                    .filter(|e| wanted(e["part"].as_str().unwrap_or("")))
                    .collect()
            }
            Music::Composed(c) => c.events(Some(shown(track, scene)))?,
        };
        if let (Some(c), "ladder") = (self.composition(), scene) {
            // Only what is counted in the stretch, and no longer than the stretch.
            events.extend(
                c.counted()?
                    .into_iter()
                    .filter(|e| second(e) < to_s)
                    .map(|mut e| {
                        let dur = e["dur"].as_f64().unwrap_or(0.0);
                        e["dur"] = json!(dur.min(to_s - second(&e)));
                        e
                    }),
            );
        }
        // Hills stand and rungs shine while their notes last; everywhere else a note is its beginning.
        let held = ["field", "ladder"].contains(&scene);
        events.retain(|e| {
            let until = if held {
                second(e) + e["dur"].as_f64().unwrap_or(0.0)
            } else {
                second(e) + 1e-9
            };
            until > from_s && second(e) < to_s + AHEAD_S
        });
        // The labels of the stretch, and at its beginning the one that stands there already.
        let labels = self.labels();
        let first = labels.partition_point(|l| l.t < from_s - 0.05);
        let soon = labels.get(first).is_some_and(|l| l.t < from_s + 1.0);
        for i in first.saturating_sub(usize::from(!soon))..labels.len() {
            let l = &labels[i];
            if l.t >= to_s {
                break;
            }
            let (t, next) = (
                l.t.max(from_s),
                labels.get(i + 1).map_or(to_s, |n| n.t.min(to_s)),
            );
            let mark = self.marks().iter().find(|m| m.t == l.t);
            let holds = mark.is_none_or(|m| m.value.is_some());
            let lasts = if holds {
                next - t
            } else {
                LABEL_S.min(next - t)
            };
            let mut e = json!({ "t": t, "dur": lasts.max(0.0), "kind": "mark", "label": l.text });
            if let Some(m) = mark {
                if let Some(claim) = &m.claim {
                    e["claim"] = json!(claim);
                }
                // Only there does a mark's number have a meaning: it is the count of cells.
                if let (Some(value), "cells") = (m.value, scene) {
                    e["value"] = json!(value);
                }
            }
            events.push(e);
        }
        if scene == "cells" {
            // The count at the beginning of the stretch, which may lie after the first division.
            let before = self
                .marks()
                .iter()
                .filter(|m| m.t <= from_s && m.short.contains(" cells"));
            let count = before.filter_map(|m| m.value).fold(1.0, f64::max);
            events.push(json!({ "t": from_s, "kind": "mark", "value": count }));
        }
        for e in &mut events {
            // The notes themselves are not counted by their values.
            if e["kind"] != "mark" {
                if let Some(e) = e.as_object_mut() {
                    e.remove("value");
                }
            }
            let t = second(e) - from_s;
            if t < 0.0 {
                e["dur"] = json!(e["dur"].as_f64().unwrap_or(0.0) + t);
            }
            e["t"] = json!(t.max(0.0));
        }
        events.sort_by(|a, b| second(a).total_cmp(&second(b)));
        let about = track.about();
        let measured = self
            .composition()
            .is_none_or(crate::album::Composition::is_measured);
        let data = if measured {
            about.credit
        } else {
            "Its numbers were given with the request and are no measurement"
        };
        let subtitle = notice.map_or(about.when.to_owned(), |n| format!("{}. {n}", about.when));
        let mut options = json!({ "duration": to_s - from_s });
        if scene == "rings" {
            // The spikes come every four to nine seconds here; one ring is over before the next begins.
            options["crossing"] = json!(3.2);
        }
        Ok(json!({
            "schema": "visuals-piece@1",
            "scene": scene,
            "title": about.title,
            "subtitle": subtitle,
            "credit": format!("Music: {AUTHOR}. {data}"),
            "licence": LICENCE,
            "note": note(track, scene, measured),
            "card": CARD_S,
            "options": options,
            "events": events,
        }))
    }

    /// Whether a stretch lies in the piece and is at least a second long.
    pub(crate) fn stretch(&self, from_s: f64, to_s: f64) -> Result<()> {
        if from_s >= 0.0 && to_s <= self.seconds() + 1e-6 && to_s - from_s >= 1.0 {
            return Ok(());
        }
        let wanted = format!(
            "inside the {:.1} s of the piece and at least one second long",
            self.seconds()
        );
        Err(AlbumError::new(
            "the stretch",
            wanted,
            format!("{from_s} to {to_s}"),
        ))
    }

    /// The scene that is seen at a second.
    pub fn scene_at(&self, second: f64) -> &'static str {
        let on = self.movements().iter().rfind(|m| m.start_s <= second);
        on.or(self.movements().first()).map_or("rain", |m| m.scene)
    }

    /// The moments with words as a caption track, WebVTT: each stands until the next one, ten seconds or as long as it takes to
    /// read it.
    pub fn captions(&self) -> String {
        self.cues(0.0, self.seconds(), 0.0, 0.0)
    }

    /// The caption track of a film of a stretch, whose title card is seen for its first `card_s` seconds and whose sound begins
    /// after `lead_s`. The first caption says what the title card says.
    pub fn film_captions(
        &self,
        from_s: f64,
        to_s: f64,
        card_s: f64,
        lead_s: f64,
    ) -> Result<String> {
        self.stretch(from_s, to_s)?;
        within("card_s", card_s, 0.0, 60.0)?;
        within("lead_s", lead_s, 0.0, 60.0)?;
        Ok(self.cues(from_s, to_s, card_s, lead_s))
    }

    fn cues(&self, from_s: f64, to_s: f64, card_s: f64, lead_s: f64) -> String {
        /// Letters that are read in a second.
        const READ: f64 = 16.0;
        let stamp = |s: f64| {
            let ms = (s * 1000.0).round() as u64;
            format!(
                "{:02}:{:02}:{:02}.{:03}",
                ms / 3_600_000,
                ms / 60_000 % 60,
                ms / 1000 % 60,
                ms % 1000
            )
        };
        let mut text = String::from("WEBVTT\n");
        let mut put = |from: f64, to: f64, words: &str| {
            if to - from > 0.2 {
                text.push_str(&format!("\n{} --> {}\n{words}\n", stamp(from), stamp(to)));
            }
        };
        if let Some(notice) = self.notice(from_s, to_s) {
            put(0.0, card_s, &format!("{}. {notice}", self.title()));
        }
        let marks = self.marks();
        for (i, m) in marks.iter().enumerate() {
            let begin = m.t.max(from_s);
            let next = marks.get(i + 1).map_or(self.seconds(), |n| n.t);
            let read = (m.text.chars().count() as f64 / READ).max(10.0);
            let until = next.min(begin + read).min(to_s);
            put(
                (begin - from_s + lead_s).max(card_s),
                until - from_s + lead_s,
                &m.text,
            );
        }
        text
    }

    /// The stretch of the piece that stands on its own best as a short upright film, and why.
    pub fn moment(&self) -> Moment {
        let at = |i: usize| self.movements()[i].start_s;
        let (from_s, to_s, why) = match self.track() {
            Track::Genesis => (
                at(2) + 16.0,
                at(2) + 45.0,
                "One cell becomes eight, and with each new cell the chord has one more note: what is seen and what is heard are the same count, and nobody needs to know the rest.",
            ),
            Track::Clock => {
                // From a tick on: the chest has twelve of them.
                let tick = (at(3) - at(2)) / 12.0;
                (
                    at(3) - tick * (34.0 / tick).floor(),
                    at(3) + 4.0,
                    "A long climb reaches its top: with every tick one more rung of the ladder lights up and the pattern has one step more, so that one waits for the next one, and then it is quiet at once.",
                )
            }
            Track::Heartbeat => (
                at(1) - 6.0,
                at(1) + 36.0,
                "The title says what will be heard. After some slow chords the heartbeat comes in under them, and the music begins to move with it: the idea of the whole piece in forty seconds.",
            ),
        };
        Moment { from_s, to_s, why }
    }
}

/// A stretch of a track for a short film.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Moment {
    /// Its first second.
    pub from_s: f64,
    /// Its last second.
    pub to_s: f64,
    /// Why it works without the rest.
    pub why: &'static str,
}
