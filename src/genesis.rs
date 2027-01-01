// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Track 1, Genesis. It is not composed again: the piece, its manifest and its record come from the released package
//! `fertilization-sonification`, byte for byte. Here it gets the events for its film and the moments with words.

use crate::notes::tidy;
use crate::piece::{Mark, Movement};
use crate::{AlbumError, Result};
use fertilization_sonification::{Options, Piece, Sound, compose};
use serde_json::{Value, json};

/// The SHA-256 of the files that were released with version 0.1.0 on 7 December 2026 and that every later version has to
/// give again: the whole piece, its notes alone, and its score.
pub const RELEASED: [(&str, &str); 3] = [
    (
        "genesis.wav",
        "6431ca29fa6e81e1c0802a472ef399be2bcc0bd702ad34f3a712a69d8fb71958",
    ),
    (
        "genesis_events.wav",
        "217817a528726b0dd8a96696cec32ea207f25d6233a6f4803cea9fc506da7702",
    ),
    (
        "genesis_score.csv",
        "7555de80ae72307615720c0d00f52dddb2a169d0fb5a1236ecf1144f912bf0a8",
    ),
];

/// The piece as it was released: the human egg, seed 0, 44,100 frames a second.
pub(crate) fn released() -> Result<Piece> {
    Ok(compose(&Options::default())?)
}

/// Its length in seconds.
pub(crate) fn seconds(piece: &Piece) -> Result<f64> {
    Ok(piece.plan.frame_count()? as f64 / f64::from(piece.plan.sample_rate))
}

/// What sounds, for the picture and for whoever asks where a note comes from: every note of the manifest, and the voices of
/// the first movement, which are no notes there.
pub(crate) fn events(piece: &Piece) -> Result<Vec<Value>> {
    let mut events = Vec::new();
    for l in piece.plan.layers.iter().filter(|l| l.movement == 0) {
        if let Sound::Flutter {
            beat_hz,
            octaves,
            enter_s,
            leave_s,
            ..
        } = &l.sound
        {
            events.push(json!({
                "t": enter_s, "dur": leave_s - enter_s, "hz": beat_hz * 2f64.powi(*octaves as i32), "level": 0.85, "pan": l.pan,
                "part": "sperm voices", "kind": "note", "claim": "genesis:SPERM-VOICES",
                "why": format!("a sperm's tail that beats {beat_hz:.1} times a second, drawn between two measured medians; heard four octaves higher"),
            }));
        }
    }
    let notes = piece.events()?;
    let names = piece
        .series
        .iter()
        .flat_map(|s| s.times.iter().map(|_| s.name.as_str()));
    for (e, name) in notes.iter().zip(names) {
        let why = match name {
            "calcium spikes" => format!("calcium spike {} of a model of the egg", e.value),
            "embryo heartbeat" => format!(
                "a heartbeat at {:.1} weeks of gestation, in real time",
                e.value
            ),
            "hour markers" if e.value == 1.0 => "one hour of the egg's time".to_owned(),
            "hour markers" => format!("{} hours of the egg's time", e.value),
            "zinc spark bell" => "the model's first zinc spark".to_owned(),
            n if n.starts_with("zinc spark") => {
                "one of the chimes around the zinc spark, an ornament".to_owned()
            }
            "1-cell stage" => "one cell".to_owned(),
            // Up to eight cells the times were measured.
            n if n.ends_with("-cell stage") && e.value > 8.0 => {
                format!("{} cells, at an assumed time", e.value)
            }
            n if n.ends_with("-cell stage") => format!("{} cells", e.value),
            n => format!("in a model of the egg: {}", plainly(n).unwrap_or(n)),
        };
        let part = plainly(name).map_or(name, |_| "a step of the waking egg");
        events.push(json!({
            "t": e.audio_s, "dur": e.dur_s, "hz": e.hz, "level": 10f64.powf(e.gain_db / 40.0).clamp(0.1, 1.0), "pan": e.pan,
            "part": part, "kind": "note", "claim": e.claim, "why": why, "value": e.value,
        }));
    }
    events.sort_by(|a, b| {
        a["t"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&b["t"].as_f64().unwrap_or(0.0))
    });
    Ok(events)
}

/// The steps of the waking egg, whose names are those of biology, for whoever does not know them; `None` for all else.
fn plainly(name: &str) -> Option<&'static str> {
    let words = [
        ("Cortical", "it closes its shell to every other sperm"),
        (
            "Resumption",
            "it goes on with the division in which it had waited",
        ),
        (
            "Second polar",
            "it gives half of its chromosomes away in a tiny second cell",
        ),
        (
            "Recruitment",
            "it begins to use the messages that it had stored",
        ),
        (
            "Pronuclei",
            "the nuclei of egg and sperm form, and the calcium spikes end",
        ),
    ];
    let found = words.iter().find(|(step, _)| name.starts_with(step));
    found.map(|(_, plain)| *plain)
}

pub(crate) fn movements(piece: &Piece) -> Result<Vec<Movement>> {
    let all = &piece.plan.movements;
    let end = seconds(piece)?;
    let told = [
        (
            "I Approach",
            "field",
            "Twelve voices, each a hill in the mist; the higher the voice, the farther the hill. One of them stays.",
        ),
        (
            "II Activation",
            "rings",
            "Each ring is one calcium spike of a model egg, which starts at one point and crosses to the other side.",
        ),
        (
            "III Cleavage",
            "cells",
            "One cell becomes two, three, four. Up to eight cells each division ends at the time at which the cells were counted; the later times are assumed.",
        ),
        (
            "IV Heart",
            "pulse",
            "A form opens with every beat of the heart. It is no picture of a heart.",
        ),
    ];
    Ok(told
        .iter()
        .enumerate()
        .map(|(i, &(name, scene, reading))| {
            Movement::new(
                name,
                scene,
                all[i].start_s,
                all.get(i + 1).map_or(end, |m| m.start_s),
                reading,
            )
        })
        .collect())
}

pub(crate) fn marks(piece: &Piece) -> Result<Vec<Mark>> {
    let start = |i: usize| piece.plan.movements[i].start_s;
    let mark = |t: f64, short: &str, text: &str| Mark::new(t, short, text);
    let mut marks = vec![
        mark(
            start(0),
            "Sperm tails, four octaves up",
            "Twelve voices flutter as fast as the tails of human sperm beat, 10 to 19 times a second. One after the other they fall silent, and one stays.",
        ),
        mark(
            start(1),
            "Six hours in two minutes",
            "The egg is awake. A deep note for each calcium spike of a model egg, about six hours in two minutes.",
        ),
        mark(start(2), "One cell", "One cell, and a single low note."),
        mark(
            start(3),
            "The heart, from week 6 of gestation on",
            "A heartbeat in real time, from 120 beats a minute in week 6 of gestation up to 176. A slower one beside it is an artistic choice and was not measured.",
        ),
    ];
    // The rows of the piece's own score: `4-cell stage`, `40.40 h`.
    for row in &piece.score {
        let Some(count) = row
            .event
            .strip_suffix("-cell stage")
            .and_then(|n| n.parse::<f64>().ok())
        else {
            continue;
        };
        if count > 1.0 {
            let new = "The chord has a new note for each new cell.";
            let (short, text) = match row.real.strip_suffix(" h (assumed)") {
                // An assumed time is not given to the hundredth of an hour, and says in both places what it is.
                Some(hours) => {
                    let hours = hours
                        .parse::<f64>()
                        .map_err(|e| AlbumError::other("Genesis", e))?;
                    let about = tidy(hours, 0);
                    (
                        format!("{count} cells: about {about} h, assumed"),
                        format!(
                            "{count} cells, about {about} hours after fertilisation; that time is assumed and not measured. {new}"
                        ),
                    )
                }
                None => (
                    format!("{count} cells: {}", row.real),
                    format!("{count} cells, {} after fertilisation. {new}", row.real),
                ),
            };
            marks.push(Mark {
                value: Some(count),
                claim: row.claims.first().cloned(),
                ..Mark::new(row.audio_s, &short, &text)
            });
        }
    }
    marks.sort_by(|a, b| a.t.total_cmp(&b.t));
    Ok(marks)
}
