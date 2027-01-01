// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Where every sound comes from. Tracks 2 and 3 have a `sonification-manifest/0.2`: the notes that carry data one by one,
//! each with its number, its time in the data and its claim, and the composed layers with the program and the seed. Genesis
//! keeps the manifest that it was released with.

use crate::album::{Composition, Music, Piece, SAMPLE_RATE};
use crate::data::{HEART_BETWEEN, SEGMENT_COUNT, SEGMENTS, record};
use crate::picture::{AUTHOR, LICENCE, beats_of};
use crate::piece::{Fact, Told};
use crate::track::Track;
use crate::{AlbumError, Result, VERSION, clock};
use functional_music_generators::Rendered;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const HERE: &str = "https://github.com/chethandvg/first-days-album";
const DATASET: &str = "https://github.com/chethandvg/biological-rhythms-dataset";
const COMPOSER: &str = "biological-harmony";
const PLAYER: &str = "functional-music-generators";
/// The version of the player that is built in; a test compares it with what the player says.
pub(crate) const PLAYER_VERSION: &str = "0.1.0";

/// What nobody should read into the music. `measured`: whether the numbers are those that were measured.
fn not_claimed(track: Track, measured: bool) -> Vec<&'static str> {
    let mut all = vec![
        "No effect of this music on health, sleep, a pregnancy or a child is claimed.",
        if measured {
            "Nothing here is a recording. Measured numbers decide when the notes that carry data sound; that they sound, and how, is a choice."
        } else {
            "Nothing here is a recording, and the numbers of this piece are no measurement: they were given by whoever made it."
        },
    ];
    match track {
        Track::Clock if !measured => {}
        Track::Clock => all.extend([
            "The clock was measured in cells in a dish and has not been recorded in an embryo. That every segment takes one tick of the same length is an assumption, and how long an embryo takes for all of its segments is not said here.",
            "The periods are round figures: around 5 hours for human cells, and 2 to 3 for those of the mouse. The study that gives the mouse's gives 5 to 6 hours for human cells. That the two clocks meet at every third tick, at every second or at each follows from the rounding and is no finding.",
            "The human and the mouse's clock do not run in one body, and they do not begin together. That they do so here, and that the mouse's is started anew with a human tick at the neck, the chest and the loins, is a choice.",
        ]),
        Track::Heartbeat => all.extend([
            "Only the median of each of the five weeks is measured. Where the rate moves from one to the next, it goes in a straight line, which is an assumption.",
            "The rates are medians of many pregnancies, week by week. They say nothing about a single one: a slower or a faster heart is not judged here.",
            "That the medians of weeks 6, 7 and 8 lie near 4 : 5 : 6 is a coincidence.",
        ]),
        Track::Genesis => {}
    }
    all
}

/// What a part of the score is, for everybody who reads: a name in plain words, and a sentence. `on_data`: whether some of its
/// notes follow the data. `turns`: how often the pattern of the clock is played in a tick.
fn layer(track: Track, part: &str, on_data: bool, turns: u32) -> (&'static str, &'static str) {
    match (track, part) {
        (Track::Clock, "segments") => (
            "the new segment",
            "One bell for each new segment, at each tick of the human clock. In every region the bells climb one step at a time from the home note; from head to tail they move from left to right.",
        ),
        (Track::Clock, "mouse") => (
            "the mouse's clock",
            "A high note for each tick of the mouse's clock, an octave higher where it ticks together with the human one. It is heard from the neck to the sacrum, and it is started anew, with a human tick, where the neck, the chest and the loins begin.",
        ),
        (Track::Clock, "pattern") if turns == 1 => (
            "the count so far",
            "The pattern under the clock: as many strokes as the region has segments so far, spread as evenly as they can be over the tick, one more with every tick.",
        ),
        (Track::Clock, "pattern") => (
            "the count so far",
            "The pattern under the clock, played twice in every tick: as many strokes as the region has segments so far, spread as evenly as they can be over half a tick, one more with every tick.",
        ),
        (Track::Clock, "memory") => (
            "the count of the region before",
            "The full pattern of the region before, an octave lower, under the next one.",
        ),
        (Track::Clock, "sweep") => (
            "all segments once more",
            "All segments once more, from head to tail, and the home note.",
        ),
        (Track::Heartbeat, "heart") => (
            "the heartbeat",
            "The heart, beat by beat in real time: a soft low sound for each beat, and a second, softer one inside the beat whose place is our choice.",
        ),
        (Track::Heartbeat, "harp") => (
            "the harp on the heartbeat",
            "A harp that plays with the beats of the heart. When it plays follows the heart; which note of the chord it plays is composed.",
        ),
        (Track::Heartbeat, "guitar") => (
            "the guitar on the heartbeat",
            "Plucked strings that play one note for each beat of the heart. When follows the heart, which note is composed.",
        ),
        (_, "drums") if on_data => (
            "the drums",
            "Soft drums made by synthesis. Their light, even strokes are the beats of the heart; the rest is composed.",
        ),
        (_, "drums") => ("the drums", "Soft drums made by synthesis."),
        (_, "glass" | "strings" | "choir" | "keys" | "piano") => {
            ("the chords", "The chords, held or struck.")
        }
        (_, "light") => (
            "the top of the chords",
            "The highest notes of the chords again, higher and very soft.",
        ),
        (_, "deep" | "bass") => (
            "the bass",
            "The lowest note of each chord, and some between.",
        ),
        (_, "answer" | "bells" | "plucks") => {
            ("single notes of the chords", "Single notes of the chord.")
        }
        _ => ("the tune", "The tune."),
    }
}

/// A record of the dataset as a source.
fn measured(claim: &str, id: &str) -> Result<Value> {
    let r = record(claim)?;
    let first = &r.sources[0];
    let mut source = json!({
        "id": id, "kind": "measured", "title": r.quantity, "claim": claim, "citation": first.cite,
        "dataset": { "name": "biological-rhythms-dataset", "url": DATASET }, "licence": "CC-BY-NC-4.0",
        "species": r.species, "method": r.method, "unit": r.unit,
        "values": r.value.map_or_else(|| [r.min, r.max].into_iter().flatten().collect(), |v| vec![v]),
    });
    if let Some(doi) = &first.doi {
        source["doi"] = json!(doi);
    }
    let notes: Vec<&str> = [r.notes.as_deref(), r.contested.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    if !notes.is_empty() {
        source["notes"] = json!(notes.join(" "));
    }
    Ok(source)
}

fn sources(c: &Composition) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    for fact in &c.facts {
        all.push(match *fact {
            Fact::Measured(claim, id) if claim == HEART_BETWEEN => json!({
                "id": id, "kind": "model", "title": "Heart rates between the weekly medians, on a straight line from the middle of one week to the middle of the next",
                "claim": claim, "dataset": { "name": "biological-rhythms-dataset", "url": DATASET }, "licence": "CC-BY-NC-4.0",
                "species": "Homo sapiens", "doi": "10.1186/s12884-020-03186-2",
                "notes": "Only the medians are measured; the line between them is the dataset's assumption.",
            }),
            Fact::Measured(claim, id) => measured(claim, id)?,
            Fact::Hearts => {
                let weeks: Vec<Value> = (6..=10).map(|w| measured(&format!("bio:HUMAN-EHR-{w}W"), "medians")).collect::<Result<_>>()?;
                let mut source = weeks[0].clone();
                source["title"] = json!("Median heart rates of human embryos at 6, 7, 8, 9 and 10 weeks of gestation");
                source["claim"] = json!("bio:HUMAN-EHR-6W");
                source["values"] = weeks.iter().map(|w| w["values"][0].clone()).collect();
                source["notes"] = json!("One record of the dataset for each week: bio:HUMAN-EHR-6W to bio:HUMAN-EHR-10W.");
                source
            }
            Fact::Segments => json!({
                "id": "segments", "kind": "measured", "title": "The most segments (somites) that were counted in human embryos: 38 or 39",
                "claim": SEGMENTS, "doi": "10.1159/000068948",
                "citation": "O'Rahilly and Müller 2003, Cells Tissues Organs 173(2):75-92, doi:10.1159/000068948; Müller and O'Rahilly 1986, American Journal of Anatomy 177(1):3-19, doi:10.1002/aja.1001770103",
                "species": "Homo sapiens", "method": "Serial sections of staged embryos", "values": [SEGMENT_COUNT], "unit": "1",
            }),
        });
    }
    // Data of somebody's own are not measured, and must not look like it.
    if let Some(data) = c.data.filter(|d| !d.is_measured()) {
        for source in &mut all {
            let id = source["id"].as_str().unwrap_or("").to_owned();
            let (values, unit) = match id.as_str() {
                "human-clock" => (json!([data.human_period_h]), "h"),
                "mouse-clock" => (json!(data.mouse_period_h), "h"),
                _ => (json!([data.segments]), "1"),
            };
            *source = json!({ "id": id, "kind": "unstated", "title": "A number that was given with the request in place of the measured one", "values": values, "unit": unit });
        }
    }
    all.push(json!({
        "id": "composed", "kind": "composed", "title": "Notes written by rules from a seed",
        "method": format!("{COMPOSER} composes the chords, the tune, the bass and the drums (its docs/composer.md states the rules); {} arranges them.", env!("CARGO_PKG_NAME")),
        "settings": { "spec": c.spec },
    }));
    Ok(all)
}

/// A note that carries data.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DataNote {
    /// The second at which it begins.
    pub t: f64,
    /// Where it stands in the data's own time: hours since the first tick for the clocks, seconds since its first beat for the
    /// heart.
    pub at: f64,
    /// Its pitch in Hz; the heart has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hz: Option<f64>,
    /// Its place from left (-1) to right (1).
    pub pan: f64,
    /// Its numbers: for a segment `segment` and `step`, for the mouse's clock `period` and `meets`, for the heart `rate` and `weeks`.
    pub values: BTreeMap<String, f64>,
}

impl Piece {
    /// The notes of tracks 2 and 3 that carry data, by their layer in the manifest: `segments` and `mouse` for the clock, `heart`
    /// for the heartbeat.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// let heart = compose(&Request::new(Track::Heartbeat))?.data_notes("heart")?;
    /// // The first beat, in the middle of week 6, lasts 60 / 117 seconds.
    /// assert_eq!(heart[0].values["rate"], 117.0);
    /// assert!((heart[1].t - heart[0].t - 60.0 / 117.0).abs() < 1e-6);
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn data_notes(&self, layer: &str) -> Result<Vec<DataNote>> {
        let c = self.composition();
        let known: BTreeSet<&str> = c.iter().flat_map(|c| &c.told).map(|t| t.part).collect();
        let Some(c) = c.filter(|_| known.contains(layer)) else {
            let known = known.into_iter().collect::<Vec<_>>().join(" or ");
            let known = if known.is_empty() {
                "a layer of track 2 or 3".to_owned()
            } else {
                known
            };
            return Err(AlbumError::new("the layer", known, format!("{layer:?}")));
        };
        let told: Vec<&Told> = c.told.iter().filter(|t| t.part == layer).collect();
        let seconds = c
            .score
            .seconds_of(&told.iter().map(|t| t.beat).collect::<Vec<_>>())?;
        let part = c.score.parts.iter().find(|p| p.name == layer);
        // Both lists are in the order of time.
        let mut notes = part.into_iter().flat_map(beats_of);
        let one = |(t, second): (&Told, f64)| {
            let n = notes.next().filter(|n| (n.beat - t.beat).abs() < 2e-6);
            let n =
                n.ok_or_else(|| AlbumError::other(layer, format!("no note at beat {}", t.beat)))?;
            let values = t
                .values
                .iter()
                .map(|(name, x)| ((*name).to_owned(), *x))
                .collect();
            Ok(DataNote {
                t: second,
                at: t.at,
                hz: n.hz,
                pan: n.pan,
                values,
            })
        };
        told.into_iter().zip(seconds).map(one).collect()
    }
}

/// The notes of a layer that carry data, one by one.
fn data_layer(piece: &Piece, c: &Composition, part: &str) -> Result<Value> {
    let notes = piece.data_notes(part)?;
    let sources: Vec<&str> = c
        .told
        .iter()
        .filter(|t| t.part == part)
        .map(|t| t.source)
        .collect();
    // The field that the pitch follows, and a pitch for each of its numbers: the points of the mapping.
    let field = if part == "segments" { "step" } else { "meets" };
    let mut pitches: Vec<(f64, f64)> = Vec::new();
    let mut events = Vec::new();
    for (n, source) in notes.iter().zip(sources) {
        let mut e = json!({ "audio_s": n.t, "at": n.at, "values": n.values, "source": source });
        if let Some(hz) = n.hz {
            e["hz"] = json!(hz);
            let key = n.values[field];
            if !pitches.iter().any(|p| p.0 == key) {
                pitches.push((key, hz));
            }
        }
        match part {
            "segments" => e["pan"] = json!(n.pan),
            "heart" => e["params"] = json!({ "gap": 60.0 / n.values["rate"] }),
            _ => {}
        }
        events.push(e);
    }
    let start = notes.first().map(|n| n.t);
    // Two clocks that always meet, as with numbers of one's own, leave out the other half of the rule.
    if let ("mouse", [(1.0, together)]) = (part, &pitches[..]) {
        pitches.push((0.0, 0.5 * together));
    }
    pitches.sort_by(|a, b| a.0.total_cmp(&b.0));
    let points: Vec<[f64; 2]> = pitches.iter().map(|p| [p.0, p.1]).collect();
    let table = |field: &str| {
        json!({
            "curve": "table", "unit": "Hz", "field": field, "points": points, "direction": "up",
            "data": [points[0][0], points[points.len() - 1][0]], "sound": [points[0][1], points[points.len() - 1][1]],
        })
    };
    let hours = json!({ "unit": "h", "per_second": c.factor / 3600.0 });
    let mapping = match part {
        "segments" => {
            let many = c.data.map_or(SEGMENT_COUNT, |d| d.segments);
            json!({
                "time": hours,
                "fields": { "segment": { "quantity": "number of the segment, from the head", "unit": "1" }, "step": { "quantity": "its number in its region", "unit": "1" } },
                "channels": {
                    "pitch": table("step"),
                    "pan": { "curve": "linear", "unit": "1", "field": "segment", "data": [1, many], "sound": [-0.6, 0.6], "direction": "up" },
                },
            })
        }
        "mouse" => json!({
            "time": hours,
            "fields": { "period": { "quantity": "period of the mouse's clock here", "unit": "h" }, "meets": { "quantity": "1 where the human clock ticks at the same moment, else 0", "unit": "1" } },
            "channels": { "pitch": table("meets") },
        }),
        _ => {
            let rates: Vec<f64> = notes.iter().map(|n| n.values["rate"]).collect();
            let (low, high) = rates
                .iter()
                .fold((f64::INFINITY, 0.0f64), |(l, h), r| (l.min(*r), h.max(*r)));
            json!({
                "time": { "unit": "s", "per_second": 1, "offset_s": start },
                "fields": { "rate": { "quantity": "the heart rate", "unit": "1/min" }, "weeks": { "quantity": "gestational age", "unit": "wk" } },
                "channels": { "gap": {
                    "curve": "custom", "unit": "s", "field": "rate", "formula": "seconds to the next beat = 60 / the rate",
                    "data": [low, high], "sound": [60.0 / low, 60.0 / high], "direction": "down",
                } },
            })
        }
    };
    let (name, legend) = layer(piece.track(), part, true, 1);
    // The bells stand at the ticks of the clock, and what they ring is the count.
    let from = if part == "segments" {
        json!(["human-clock", "segments"])
    } else {
        json!(c.behind[part])
    };
    Ok(json!({
        "id": part, "kind": "events", "name": name, "legend": legend, "sources": from,
        "start_s": start, "end_s": piece.seconds(), "mapping": mapping, "events": events,
    }))
}

/// The manifest of track 2 or 3.
fn of_composition(
    piece: &Piece,
    c: &Composition,
    rendered: Option<&Rendered>,
    score_file: Option<(&str, &str)>,
) -> Result<Value> {
    let track = piece.track();
    let seconds = piece.seconds();
    let mut layers = Vec::new();
    for part in &c.score.parts {
        if c.told.iter().any(|t| t.part == part.name) {
            layers.push(data_layer(piece, c, &part.name)?);
            continue;
        }
        // From the notes themselves: a part names a source only where one of its notes follows it.
        let data = &c.behind[&part.name];
        let turns = match track {
            Track::Clock => clock::VERSIONS[piece.request().version as usize - 1].turns,
            _ => 1,
        };
        let (name, legend) = layer(track, &part.name, !data.is_empty(), turns);
        let mut from = vec!["composed"];
        from.extend(data);
        let mut layer = json!({
            "id": part.name, "kind": "composed", "name": name, "legend": legend, "sources": from, "start_s": 0, "end_s": seconds,
            "made_by": { "name": COMPOSER, "version": c.composer, "seed": c.seed, "settings": { "genre": piece.genre(), "arranged_by": env!("CARGO_PKG_NAME") } },
        });
        if let Some((path, sha256)) = score_file {
            layer["score"] =
                json!({ "schema": "score@1", "file": { "path": path, "sha256": sha256 } });
        }
        layers.push(layer);
    }
    if let Some(bed) = &c.band.bed {
        layers.push(json!({
            "id": "noise", "kind": "composed", "name": "soft noise", "legend": "Very soft noise under the music. It is made by a program and carries no data.", "sources": ["composed"],
            "start_s": 0, "end_s": seconds, "made_by": { "name": PLAYER, "version": PLAYER_VERSION, "seed": c.seed, "settings": bed },
        }));
    }
    let sections: Vec<Value> = piece
        .movements()
        .iter()
        .map(|m| json!({ "name": m.name, "start_s": m.start_s, "end_s": m.end_s.min(seconds) }))
        .collect();
    let hundredth = |x: f64| (x * 100.0).round() / 100.0;
    let outputs: Vec<Value> = rendered.into_iter().map(|f| {
        let mut output = json!({
            "path": f.path, "media_type": "audio/wav", "encoding": "pcm16", "sha256": f.sha256, "bytes": f.bytes, "sample_rate": SAMPLE_RATE,
            "channels": 2, "frames": f.frames, "duration_s": f.frames as f64 / f64::from(SAMPLE_RATE),
        });
        if let Some(m) = f.measured {
            output["loudness"] = json!({
                "integrated_lufs": hundredth(m.integrated_lufs), "true_peak_dbtp": hundredth(m.true_peak_dbtp), "sample_peak_dbfs": hundredth(m.peak_dbfs),
                "method": "ITU-R BS.1770 by audio-safety-math; true peak from eight values a sample",
            });
        }
        output
    }).collect();
    Ok(json!({
        "schema": "sonification-manifest/0.2",
        "title": format!("{}, version {}", piece.title(), piece.request().version),
        "language": "en",
        "creators": [{ "name": AUTHOR, "url": "https://github.com/chethandvg", "role": "music and sonification" }],
        "licence": LICENCE,
        "text_alternative": piece.in_words(),
        "claims_not_made": not_claimed(track, c.is_measured()),
        "sections": sections,
        "sources": sources(c)?,
        "layers": layers,
        "render": {
            "software": [
                { "name": env!("CARGO_PKG_NAME"), "version": VERSION, "url": HERE },
                { "name": PLAYER, "version": PLAYER_VERSION, "url": "https://github.com/chethandvg/functional-music-generators" },
            ],
            "sample_rate": SAMPLE_RATE,
            "seed": c.seed,
            "settings": { "request": piece.request(), "faster_than_life": c.factor, "band": c.band },
            "steps": [
                "Every sound is made by synthesis; there are no recordings.",
                "Notes that carry data begin on their second exactly; some composed ones begin a few milliseconds early or late, as with people.",
            ],
        },
        "outputs": outputs,
    }))
}

impl Piece {
    /// The manifest: which layers there are, what each one follows, and for every note that carries data its number, its time
    /// and its source. With `rendered` it describes that sound file too. Genesis has the manifest of its own package, which
    /// is written together with its sound: [`Piece::write_folder`] and [`genesis_files`](crate::genesis_files) give it, and
    /// here it is an error.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// let manifest = compose(&Request::new(Track::Clock))?.manifest(None)?;
    /// let segments = manifest["layers"].as_array().unwrap().iter().find(|l| l["id"] == "segments").unwrap();
    /// // Ten hours after the first tick of the clock, 2700 times faster than life:
    /// assert_eq!((&segments["events"][2]["at"], segments["events"][2]["audio_s"].as_f64()), (&10.0.into(), Some(13.333333333333334)));
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn manifest(&self, rendered: Option<&Rendered>) -> Result<Value> {
        self.manifest_with(rendered, None)
    }

    pub(crate) fn manifest_with(
        &self,
        rendered: Option<&Rendered>,
        score_file: Option<(&str, &str)>,
    ) -> Result<Value> {
        match &self.music {
            Music::Composed(c) => of_composition(self, c, rendered, score_file),
            Music::Released(_) => Err(AlbumError::other(
                "the manifest",
                "that of Genesis is written together with its sound",
            )),
        }
    }
}
