// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The tracks as pieces of music and as data: where every note that carries data stands, that the heart never pauses, that
//! another number is another piece, that all of it is the same on every run.

use biological_harmony::{Role, score_problems};
use biological_rhythms_dataset::{get, heart_rate_at};
use first_days_album::{
    CARD_S, ClockData, Piece, RELEASED, Request, SHORT_CARD_S, Track, compose, genesis_files,
    sha256_hex, tracks,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn piece(track: Track, version: u32) -> Piece {
    compose(&Request {
        version,
        ..Request::new(track)
    })
    .unwrap()
}

/// The first version of the clock with numbers of somebody's own.
fn clock_with(human_period_h: f64, mouse_period_h: [f64; 2], segments: u32) -> Piece {
    let data = ClockData {
        human_period_h,
        mouse_period_h,
        segments,
    };
    compose(&Request {
        data: Some(data),
        ..Request::new(Track::Clock)
    })
    .unwrap()
}

/// All texts in a JSON value, one a line, without its numbers and its field names.
fn texts(value: &Value, into: &mut String) {
    match value {
        Value::String(text) => {
            into.push_str(text);
            into.push('\n');
        }
        Value::Array(all) => all.iter().for_each(|v| texts(v, into)),
        Value::Object(all) => all.values().for_each(|v| texts(v, into)),
        _ => {}
    }
}

/// Every version of tracks 2 and 3.
fn composed() -> Vec<Piece> {
    let two = [Track::Clock, Track::Heartbeat];
    two.into_iter()
        .flat_map(|t| (1..=3).map(move |v| piece(t, v)))
        .collect()
}

fn layer(manifest: &Value, id: &str) -> Value {
    let layers = manifest["layers"].as_array().unwrap();
    layers
        .iter()
        .find(|l| l["id"] == id)
        .unwrap_or_else(|| panic!("no layer {id}"))
        .clone()
}

fn numbers(layer: &Value, field: &str) -> Vec<f64> {
    layer["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.pointer(field).and_then(Value::as_f64).unwrap())
        .collect()
}

#[test]
fn every_score_keeps_the_rules_of_its_format_and_lasts_three_to_five_minutes() {
    for p in composed() {
        let score = p.score().unwrap();
        assert_eq!(
            score_problems(&serde_json::to_value(score).unwrap()),
            Vec::<String>::new(),
            "{}",
            p.slug()
        );
        assert!(
            (180.0..300.0).contains(&p.seconds()),
            "{} lasts {} s",
            p.slug(),
            p.seconds()
        );
        // Everybody in the band has something to play, and every part has somebody to play it.
        let players: Vec<&String> = p.band().unwrap().players.keys().collect();
        let mut parts: Vec<&String> = score.parts.iter().map(|p| &p.name).collect();
        parts.sort();
        assert_eq!(parts, players, "{}", p.slug());
        // Each part is a layer of the manifest, made from data or composed, and says by what.
        let manifest = p.manifest(None).unwrap();
        for part in parts {
            let l = layer(&manifest, part);
            let known = if l["kind"] == "composed" {
                l["made_by"]["version"].is_string() && l["made_by"]["seed"].is_u64()
            } else {
                l["mapping"].is_object() && !l["sources"].as_array().unwrap().is_empty()
            };
            assert!(known, "{} {part}: {l}", p.slug());
        }
    }
}

/// The segments stand at the ticks of the measured clock, the mouse's strokes at those of its own, and both where the
/// stated factor puts them. The numbers are worked out here once more from the dataset.
#[test]
fn the_clocks_keep_their_measured_time() {
    let hours = get("bio:HUMAN-SEGMENTATION-CLOCK-PERIOD")
        .unwrap()
        .value
        .unwrap();
    let mouse = get("bio:MOUSE-SEGMENTATION-CLOCK-PERIOD").unwrap();
    let (short, long) = (mouse.min.unwrap(), mouse.max.unwrap());
    for (version, factor) in [(1, 2700.0), (2, 3000.0), (3, 4000.0)] {
        let p = piece(Track::Clock, version);
        assert_eq!(p.faster_than_life(), Some(factor));
        let manifest = p.manifest(None).unwrap();
        let segments = layer(&manifest, "segments");
        let times = numbers(&segments, "/audio_s");
        assert_eq!(times.len(), 39);
        for (k, t) in times.iter().enumerate() {
            assert!(
                (t - k as f64 * hours * 3600.0 / factor).abs() < 1e-6,
                "segment {k} at {t}"
            );
        }
        // In every region the bells begin at the home note and climb.
        let (steps, hz) = (
            numbers(&segments, "/values/step"),
            numbers(&segments, "/hz"),
        );
        for i in 1..39 {
            assert_eq!(steps[i] > 1.0, hz[i] > hz[i - 1], "segment {i}");
            assert_eq!(steps[i] == 1.0, hz[i] == hz[0]);
        }
        let strokes = layer(&manifest, "mouse");
        let (times, periods) = (
            numbers(&strokes, "/audio_s"),
            numbers(&strokes, "/values/period"),
        );
        let meets = numbers(&strokes, "/values/meets");
        assert_eq!(
            (times[0], periods[0]),
            (4.0 * hours * 3600.0 / factor, long)
        );
        for i in 1..times.len() {
            let gap = (times[i] - times[i - 1]) * factor / 3600.0;
            // Inside a region the strokes are one period apart; into the next one a new count begins at a human tick.
            let inside = periods[i] == periods[i - 1] && (gap - periods[i]).abs() < 1e-6;
            assert!(
                inside || (meets[i] == 1.0 && gap <= periods[i - 1] + 1e-6),
                "stroke {i} after {gap} hours"
            );
            let ticks = times[i] * factor / 3600.0 / hours;
            assert_eq!(
                meets[i] == 1.0,
                (ticks - ticks.round()).abs() < 1e-6,
                "stroke {i}"
            );
        }
        for period in [short, 0.5 * (short + long), long] {
            assert!(periods.contains(&period), "{period}");
        }
    }
}

/// Every beat of the heart lasts its real time at the rate that the dataset gives for its age.
#[test]
fn the_heart_beats_in_real_time_and_never_pauses() {
    for version in 1..=3 {
        let p = piece(Track::Heartbeat, version);
        let heart = layer(&p.manifest(None).unwrap(), "heart");
        let (times, rates) = (numbers(&heart, "/audio_s"), numbers(&heart, "/values/rate"));
        let weeks = numbers(&heart, "/values/weeks");
        assert!(times.len() > 550, "{}", times.len());
        for i in 0..times.len() {
            assert!((rates[i] - heart_rate_at(weeks[i]).unwrap()).abs() < 1e-12);
            if i > 0 {
                let gap = times[i] - times[i - 1];
                assert!(
                    (gap - 60.0 / rates[i - 1]).abs() < 2e-5,
                    "version {version}, beat {i}: {gap} s at {}",
                    rates[i - 1]
                );
                assert!(weeks[i] >= weeks[i - 1]);
            }
        }
        // It begins at the median of week 6 and has every other median too.
        assert_eq!((weeks[0], rates[0]), (6.5, 117.0));
        for median in [117.0, 146.0, 174.0, 176.0] {
            assert!(
                rates.iter().any(|r| (r - median).abs() < 0.2),
                "version {version}: {median}"
            );
        }
        assert_eq!(
            (weeks[weeks.len() - 1], rates[rates.len() - 1]),
            (10.5, 174.0)
        );
        // It goes on to the very end of the score, while everything fades.
        let end = p.score().unwrap().duration_s().unwrap();
        assert!(
            end - times[times.len() - 1] < 0.36,
            "the last beat is {} s before the end",
            end - times[times.len() - 1]
        );
        let fades = p.band().unwrap().fades.out_s;
        assert!(fades >= 12.0 && p.seconds() - end <= 1.0 + 1e-9);
    }
}

/// Whoever plays data is never early or late, and all other notes that name a measured claim stand on a beat of the data.
#[test]
fn notes_that_carry_data_are_played_on_time() {
    for p in composed() {
        let (score, band) = (p.score().unwrap(), p.band().unwrap());
        for part in &score.parts {
            let measured = part
                .notes
                .iter()
                .any(|n| n.claim.as_ref().is_some_and(|c| c.starts_with("bio:")));
            if measured {
                assert_eq!(
                    band.players[&part.name].loose_ms,
                    0.0,
                    "{} {}",
                    p.slug(),
                    part.name
                );
            }
        }
        if p.track() == Track::Heartbeat {
            let beats: Vec<f64> = {
                let heart = score.parts.iter().find(|p| p.name == "heart").unwrap();
                heart
                    .notes
                    .iter()
                    .filter(|n| n.claim.is_some())
                    .map(|n| n.beat)
                    .collect()
            };
            let others = score
                .parts
                .iter()
                .flat_map(|p| &p.notes)
                .filter(|n| n.claim.is_some());
            for n in others {
                assert!(
                    beats.iter().any(|b| (b - n.beat).abs() < 1e-5),
                    "{} at beat {}",
                    p.slug(),
                    n.beat
                );
            }
        }
    }
}

/// The mouse's clock is heard from the neck to the sacrum, and it is started anew with a human tick at the neck, at the chest and
/// at the loins, where one of its strokes comes too soon. Whatever tells of it says so.
#[test]
fn the_mouses_clock_is_started_anew_and_the_words_say_so() {
    for version in 1..=3 {
        let p = piece(Track::Clock, version);
        let strokes = p.data_notes("mouse").unwrap();
        let hours: Vec<f64> = strokes.iter().map(|n| n.at).collect();
        assert_eq!((hours[0], hours[hours.len() - 1]), (4.0 * 5.0, 33.5 * 5.0));
        let odd: Vec<(f64, f64)> = (1..hours.len())
            .filter(|i| (hours[*i] - hours[i - 1] - strokes[i - 1].values["period"]).abs() > 1e-9)
            .map(|i| (hours[i], hours[i] - hours[i - 1]))
            .collect();
        // At the chest after one hour in place of three; at the loins it had just been its time.
        assert_eq!(odd, [(60.0, 1.0)]);
        // The words about it come with its first stroke, and with the first one of every other period.
        for (period, words) in [
            (3.0, "joins in"),
            (2.0, "every 2 hours now"),
            (2.5, "2.5 hours"),
        ] {
            let first = strokes.iter().find(|n| n.values["period"] == period);
            let t = first.unwrap().t;
            let mark = p.marks().iter().find(|m| m.text.contains(words)).unwrap();
            assert!((mark.t - t).abs() < 1e-6, "{words}: {} and {t}", mark.t);
        }
        let manifest = p.manifest(None).unwrap();
        let legend = layer(&manifest, "mouse")["legend"].to_string();
        assert!(legend.contains("started anew"), "{legend}");
        assert!(
            manifest["claims_not_made"]
                .to_string()
                .contains("started anew")
        );
    }
}

/// What the page, the installation and the pictures say in numbers is what is heard at that second.
#[test]
fn the_number_that_is_shown_is_that_of_the_moment() {
    let numbers = |text: &str| -> Vec<f64> {
        let words = text.split(|c: char| !c.is_ascii_digit());
        words.filter_map(|w| w.parse().ok()).collect()
    };
    for version in 1..=3 {
        let p = piece(Track::Heartbeat, version);
        for beat in p.data_notes("heart").unwrap() {
            let (rate, weeks) = (beat.values["rate"], beat.values["weeks"]);
            let label = p.labels().iter().rfind(|l| l.t <= beat.t + 1e-6).unwrap();
            let mark = p.marks().iter().rfind(|m| m.t <= beat.t + 1e-6).unwrap();
            if mark.value.is_none() {
                continue; // the end, whose words have no number
            }
            let said = numbers(&label.text);
            let fits = match said[..] {
                [week, n] => (week - weeks).abs() < 1.5 && (n - rate).abs() <= 3.0,
                [week, a, b] => {
                    let (low, high) = (a.min(b), a.max(b));
                    (week - weeks).abs() < 1.5 && rate > low - 1.0 && rate < high + 1.0
                }
                _ => false,
            };
            assert!(
                fits,
                "{}, {:.1} s: {rate} and {}",
                p.slug(),
                beat.t,
                label.text
            );
            // The sentence covers every rate until the next one: its numbers lie around the rate, or one is close to it.
            let all = numbers(&mark.text);
            let around = all[1..].iter().any(|n| *n <= rate + 1.0)
                && all[1..].iter().any(|n| *n >= rate - 1.0);
            assert!(
                around,
                "{}, {:.1} s: {rate} and {}",
                p.slug(),
                beat.t,
                mark.text
            );
        }
        // In the pictures too, a number is seen for as long as it holds.
        for (picture, m) in p.pictures().unwrap().iter().zip(p.movements()).skip(1) {
            let labels = picture["events"].as_array().unwrap().iter();
            let labels: Vec<&Value> = labels.filter(|e| e["label"].is_string()).collect();
            let ends = |e: &Value| e["t"].as_f64().unwrap() + e["dur"].as_f64().unwrap();
            let whole = labels[0]["t"].as_f64().unwrap() < 1e-6
                && labels
                    .windows(2)
                    .all(|l| (ends(l[0]) - l[1]["t"].as_f64().unwrap()).abs() < 1e-6);
            assert!(whole, "{}, {}", p.slug(), m.name);
        }
        // The marks begin with the weeks, and with the movement that is called the last week.
        let last = p.marks().iter().find(|m| m.short.starts_with("Week 10"));
        let week = p.movements()[3].start_s;
        assert!((last.unwrap().t - week).abs() < 5.0, "{}", p.slug());
    }
    for version in 1..=3 {
        let p = piece(Track::Clock, version);
        for n in p.data_notes("segments").unwrap() {
            let (k, label) = (
                n.values["segment"],
                p.labels().iter().find(|l| (l.t - n.t).abs() < 1e-6),
            );
            let text = &label
                .unwrap_or_else(|| panic!("segment {k} has no label"))
                .text;
            let count = format!("Segment {k} of 39");
            assert!(
                *text == count || text.starts_with(&format!("Segments {k} to")),
                "{text}"
            );
        }
    }
}

/// A layer of the manifest names the sources that its notes really have, and no other.
#[test]
fn every_layer_names_the_sources_of_its_notes() {
    for p in composed() {
        let (manifest, slug) = (p.manifest(None).unwrap(), p.slug());
        let mut used = BTreeSet::from(["composed".to_owned()]);
        for part in &p.score().unwrap().parts {
            let l = layer(&manifest, &part.name);
            let mut wanted = BTreeSet::new();
            if l["kind"] == "composed" {
                wanted.insert("composed");
            }
            for claim in part.notes.iter().filter_map(|n| n.claim.as_deref()) {
                wanted.extend(match claim {
                    "bio:HUMAN-SEGMENTATION-CLOCK-PERIOD" => vec!["human-clock"],
                    "bio:MOUSE-SEGMENTATION-CLOCK-PERIOD" => vec!["mouse-clock"],
                    "album:SEGMENT-COUNT" => vec!["human-clock", "segments"],
                    "bio:HEART-RATE-AT" => vec!["between"],
                    median => {
                        assert!(median.starts_with("bio:HUMAN-EHR-"), "{median}");
                        vec!["medians"]
                    }
                });
            }
            if part.name == "segments" {
                wanted.insert("segments"); // what the bells ring is the count
            }
            let said: BTreeSet<&str> = l["sources"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap())
                .collect();
            assert_eq!(said, wanted, "{slug} {}", part.name);
            // That the beats between two medians follow a straight line is said, and nothing on it is called measured.
            if said.contains("between") {
                let none = manifest["claims_not_made"].to_string();
                assert!(none.contains("a straight line, which is an assumption"));
            }
            used.extend(said.into_iter().map(str::to_owned));
            // Words about the heart stand only where the heart is.
            let legend = l["legend"].as_str().unwrap();
            assert!(!legend.contains("measured"), "{legend}");
            assert_eq!(
                part.name == "drums" && legend.contains("the heart"),
                slug == "heartbeat-2" && part.name == "drums",
                "{slug} {}: {legend}",
                part.name
            );
        }
        let sources = manifest["sources"].as_array().unwrap();
        let listed: BTreeSet<String> = sources
            .iter()
            .map(|s| s["id"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(listed, used, "{slug}");
    }
    // The pattern is played twice in every tick where the legend says so.
    for version in 1..=3 {
        let p = piece(Track::Clock, version);
        let legend = layer(&p.manifest(None).unwrap(), "pattern")["legend"].to_string();
        let parts = &p.score().unwrap().parts;
        let notes = parts
            .iter()
            .find(|p| p.name == "pattern")
            .unwrap()
            .notes
            .len();
        assert_eq!(
            (legend.contains("twice in every tick"), notes),
            (version == 3, [163, 163, 326][version as usize - 1])
        );
    }
    // The paper that the dataset does not have is cited as in the ledger.
    let cited = piece(Track::Clock, 1).manifest(None).unwrap()["sources"].to_string();
    let ledger = include_str!("../claims.yaml");
    for part in [
        "173(2):75-92",
        "10.1159/000068948",
        "177(1):3-19",
        "10.1002/aja.1001770103",
    ] {
        assert!(cited.contains(part) && ledger.contains(part), "{part}");
    }
}

/// What a picture leaves out is what its words say: chords, bells and drums that carry no data, and in some scenes the rest.
#[test]
fn what_carries_the_data_and_the_tune_is_drawn() {
    for p in composed() {
        let slug = p.slug();
        let mut seen = BTreeSet::new();
        for (picture, m) in p.pictures().unwrap().iter().zip(p.movements()) {
            let sounds = |t: f64| t >= m.start_s - 1e-6 && t < m.end_s - 1e-6;
            let score = p.score().unwrap();
            let drawn: Vec<(f64, u64)> = picture["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["kind"] != "mark" && e["part"] != "counted")
                .map(|e| {
                    let hz = e["hz"].as_f64().unwrap_or(0.0);
                    ((e["t"].as_f64().unwrap() + m.start_s), (1000.0 * hz) as u64)
                })
                .collect();
            for part in &score.parts {
                let beats: Vec<f64> = part.notes.iter().map(|n| n.beat).collect();
                let times = score.seconds_of(&beats).unwrap();
                let notes = part.notes.iter().zip(times).filter(|(_, t)| sounds(*t));
                let notes: Vec<_> = notes
                    .filter(|(n, _)| part.name != "heart" || n.claim.is_some())
                    .collect();
                if notes.is_empty() {
                    continue;
                }
                let is_drawn = notes.iter().all(|(n, t)| {
                    let hz = (1000.0 * n.hz.unwrap_or(0.0)) as u64;
                    drawn.iter().any(|d| d.1 == hz && (d.0 - t).abs() < 1e-4)
                });
                if is_drawn {
                    seen.insert(part.name.as_str());
                }
                // The clock and the heart are seen in every movement in which they are heard.
                let data = ["segments", "pattern", "heart"].contains(&part.name.as_str())
                    || (part.name == "mouse" && m.scene == "orbit");
                assert!(is_drawn || !data, "{slug}, {}: {}", m.name, part.name);
                // In the rain the tune, the bass and what plays with the heart are drawn too, and the reading says what is not.
                if m.scene == "rain" {
                    let free = matches!(
                        part.role,
                        Role::Pad | Role::Bell | Role::Texture | Role::Drums
                    ) || part.name == "memory"
                        || part.name == "plucks";
                    assert!(is_drawn || free, "{slug}, {}: {}", m.name, part.name);
                    assert!(
                        m.reading
                            .ends_with("the rest of the music is heard and not drawn.")
                    );
                }
            }
        }
        assert!(seen.len() >= 4, "{slug}: {seen:?}");
    }
    // The ladder: a rung for each segment of the region, which shines from its tick to the end of the region.
    let p = piece(Track::Clock, 1);
    let chest = &p.pictures().unwrap()[2];
    assert_eq!(chest["scene"], "ladder");
    let events = chest["events"].as_array().unwrap();
    let rungs: Vec<&Value> = events.iter().filter(|e| e["part"] == "counted").collect();
    let ends: Vec<f64> = rungs
        .iter()
        .map(|e| e["t"].as_f64().unwrap() + e["dur"].as_f64().unwrap())
        .collect();
    assert_eq!(rungs.len(), 12);
    assert!(ends.iter().all(|t| (t - 80.0).abs() < 1e-6), "{ends:?}");
}

/// Whoever meets a film by chance reads first what will be heard.
#[test]
fn the_title_card_and_the_captions_say_that_a_heartbeat_comes() {
    let heart = "the heartbeat of human embryos";
    for t in tracks() {
        for v in t.versions {
            let p = piece(t.name, v.number);
            let first = p.pictures().unwrap()[0].clone();
            let card = first["subtitle"].as_str().unwrap();
            assert!(card.contains(t.card) && card.contains(t.when) && card.len() < 300);
            assert_eq!(card.contains(heart), t.name != Track::Clock);
            assert!(first["card"].as_f64().unwrap() >= card.len() as f64 / 25.0);
            // The film's captions: the card first, then every caption later by as much.
            let film = p.film_captions(0.0, p.seconds(), CARD_S, CARD_S).unwrap();
            let start = format!(
                "WEBVTT\n\n00:00:00.000 --> 00:00:07.000\n{}. {}\n",
                t.title, t.card
            );
            assert!(film.starts_with(&start), "{film}");
            assert_eq!(film.matches(" --> ").count(), p.marks().len() + 1);
            // No sentence names a time: the clocks of a film and of a short are others than that of the track.
            for line in film.lines().filter(|l| !l.contains(" --> ")) {
                let clock =
                    |w: &[u8]| w[0].is_ascii_digit() && w[1] == b':' && w[2].is_ascii_digit();
                assert!(!line.as_bytes().windows(3).any(clock), "{line}");
            }
            // The short: its card is over before its heart begins, and what it says is heard in it.
            let m = p.moment();
            let scene = p.scene_at(0.5 * (m.from_s + m.to_s));
            let short = p.picture(m.from_s, m.to_s, scene).unwrap();
            let words = short["subtitle"].as_str().unwrap();
            assert_eq!(words.contains(heart), t.name == Track::Heartbeat);
            let at_once =
                |e: &Value| e["t"].as_f64().is_some_and(|t| t < 1e-6) && e["label"].is_string();
            let events = short["events"].as_array().unwrap();
            assert!(events.iter().any(at_once), "{}", p.slug());
            if t.name == Track::Heartbeat {
                let begins = p.data_notes("heart").unwrap()[0].t - m.from_s;
                assert!(begins >= SHORT_CARD_S, "{begins}");
                assert!(
                    p.film_captions(m.from_s, m.to_s, SHORT_CARD_S, 0.0)
                        .unwrap()
                        .contains(heart)
                );
            }
        }
    }
    // A stretch without the heart does not speak of one.
    let words = |p: &Piece, to: f64, scene: &str| {
        p.picture(1.0, to, scene).unwrap()["subtitle"].to_string()
    };
    assert!(!words(&piece(Track::Genesis, 1), 30.0, "field").contains(heart));
    assert!(words(&piece(Track::Genesis, 1), 250.0, "pulse").contains(heart));
    assert!(!words(&piece(Track::Heartbeat, 1), 12.0, "field").contains(heart));
    assert!(
        piece(Track::Clock, 1)
            .film_captions(0.0, 20.0, f64::NAN, 0.0)
            .is_err()
    );
}

/// What the film shows of an assumed time says in both places that it is one, as the piece's own list does.
#[test]
fn assumed_times_are_called_assumed() {
    let p = piece(Track::Genesis, 1);
    let files = include_str!("fixtures/genesis_assumed.csv");
    let mut assumed = 0;
    for m in p.marks().iter().filter(|m| m.value.is_some()) {
        let count = m.value.unwrap();
        let row = files
            .lines()
            .find(|l| l.starts_with(&format!("{count},")))
            .unwrap();
        let is = row.ends_with("assumed");
        assumed += usize::from(is);
        assert_eq!(
            (m.short.contains("assumed"), m.text.contains("assumed")),
            (is, is),
            "{row}"
        );
    }
    assert_eq!(assumed, 4);
    let note = p.pictures().unwrap()[2]["note"].to_string();
    assert!(note.contains("up to 8 cells at measured times, the later ones assumed"));
}

/// With numbers of one's own nothing looks measured: no claim, no paper, no "real timing data", and no sentence that was made for
/// other numbers.
#[test]
fn numbers_of_ones_own_carry_no_claim_and_the_words_fit_them() {
    for (human, mouse, segments, wanted) in [
        (
            5.5,
            [2.0, 3.0],
            38,
            &[
                "every 6th tick",
                "about 2.2 times as often",
                "The last four",
                "5, 5, 4 in the regions",
            ][..],
        ),
        (
            5.0,
            [2.1, 3.2],
            39,
            &[
                "do not meet again",
                "every 2.65 hours",
                "about 1.9 times as often",
            ],
        ),
        (
            3.0,
            [1.0, 8.0],
            48,
            &[
                "A second clock joins in",
                "every 8 hours, against every 3 of",
                "every hour now",
                "The last 14",
                "more seldom",
            ],
        ),
        (
            4.0,
            [6.0, 6.0],
            35,
            &[
                "A second, slower clock joins in, the mouse's: a tick every 6 hours",
                "Segment 35: the tail bone",
                "The last one,",
                "every third tick",
            ],
        ),
        (
            8.0,
            [8.0, 8.0],
            36,
            &["exactly as often", "they meet at every tick"],
        ),
        (
            6.0,
            [2.0, 2.0],
            47,
            &["exactly 3 times as often", "Twelve segments. The ladder"],
        ),
    ] {
        let p = clock_with(human, mouse, segments);
        let pictures = p.pictures().unwrap();
        let manifest = p.manifest(None).unwrap();
        let whole = json!([p.summary(), p.captions(), pictures, manifest]);
        let mut told = String::new();
        texts(&whole, &mut told);
        for words in wanted {
            assert!(
                told.contains(words),
                "{human} {mouse:?} {segments}: {words}"
            );
        }
        for never in [
            "bio:",
            "album:",
            "Matsuda",
            "Rahilly",
            "real timing data",
            "0000000",
            "999999",
            "5, 5 and 5",
            "\"measured\"",
            "round figures",
        ] {
            assert!(
                !told.contains(never),
                "{human} {mouse:?} {segments}: {never}"
            );
        }
        assert_eq!(told.contains("longest climb"), segments < 46);
        let notes = p.score().unwrap().parts.iter().flat_map(|p| &p.notes);
        assert!(notes.clone().all(|n| n.claim.is_none()));
        // The rule by which the mouse's clock is high or low is told whole, also where it is always high.
        let rule = &layer(&manifest, "mouse")["mapping"]["channels"]["pitch"]["points"];
        let hz = |i: usize| rule[i][1].as_f64().unwrap();
        assert!((hz(1) / hz(0) - 2.0).abs() < 1e-6, "{rule}");
        // The clocks still say where each of their notes stands.
        assert_eq!(p.data_notes("segments").unwrap().len(), segments as usize);
        assert!(!p.data_notes("mouse").unwrap().is_empty());
        assert!(
            manifest["claims_not_made"]
                .to_string()
                .contains("are no measurement")
        );
    }
    // The measured numbers, given by hand, are the measured ones.
    let same = clock_with(5.0, [2.0, 3.0], 39);
    assert!(
        same.marks()[0].claim.is_some() && same.in_words() == piece(Track::Clock, 1).in_words()
    );
}

/// The length in words is that of the documents and the page: the seconds that are over.
#[test]
fn a_length_never_has_sixty_seconds() {
    let mut ends = Vec::new();
    for tenth in 0..60 {
        let p = compose(&Request {
            version: 2,
            data: Some(ClockData {
                human_period_h: 4.8 + 0.005 * f64::from(tenth),
                ..ClockData::measured().unwrap()
            }),
            ..Request::new(Track::Clock)
        })
        .unwrap();
        let whole = p.seconds() as u32;
        let said = format!(
            "It lasts {} minutes and {} seconds.",
            whole / 60,
            whole % 60
        );
        assert!(
            p.in_words().contains(&said),
            "{}: {}",
            p.seconds(),
            p.in_words()
        );
        ends.push(p.seconds() % 60.0);
    }
    assert!(
        ends.iter().any(|s| *s >= 59.5),
        "no length near a full minute was tried"
    );
}

#[test]
fn another_number_is_another_piece() {
    let measured = ClockData::measured().unwrap();
    let with = |data: ClockData| {
        compose(&Request {
            data: Some(data),
            ..Request::new(Track::Clock)
        })
        .unwrap()
    };
    let print = |p: &Piece| p.score().unwrap().fingerprint();
    let usual = piece(Track::Clock, 1);
    assert_eq!(print(&with(measured)), print(&usual));
    assert!(with(measured).band().unwrap().gain_db.is_some());

    // One change of each number is another sound too. The stretch lies in the neck, where the mouse's clock is heard.
    let sound = |p: &Piece| p.fingerprint(30.0, 32.0).unwrap();
    let usual_sound = sound(&usual);
    assert_eq!(sound(&with(measured)), usual_sound);
    for (human, mouse, segments) in [
        (5.1, [2.0, 3.0], 39),
        (5.0, [2.0, 3.1], 39),
        (5.0, [2.0, 3.0], 38),
    ] {
        assert_ne!(
            sound(&clock_with(human, mouse, segments)),
            usual_sound,
            "{human} {mouse:?} {segments}"
        );
    }

    let slower = with(ClockData {
        human_period_h: 6.0,
        ..measured
    });
    assert_ne!(print(&slower), print(&usual));
    assert_eq!(slower.score().unwrap().tempo[0].bpm, 60.0);
    assert!((slower.seconds() - 7.0 - 1.2 * (usual.seconds() - 7.0)).abs() < 1e-6);
    // The loudness is found anew for it.
    assert_eq!(slower.band().unwrap().gain_db, None);

    let quicker_mouse = with(ClockData {
        mouse_period_h: [1.0, 3.0],
        ..measured
    });
    // Where the notes stand and what they are; claims stand beside measured numbers only.
    let part = |p: &Piece, name: &str| {
        let parts = &p.score().unwrap().parts;
        let mut notes = parts.iter().find(|p| p.name == name).unwrap().notes.clone();
        notes.iter_mut().for_each(|n| n.claim = None);
        notes
    };
    assert_ne!(part(&quicker_mouse, "mouse"), part(&usual, "mouse"));
    assert_eq!(part(&quicker_mouse, "segments"), part(&usual, "segments"));

    for segments in 35..=48 {
        let p = with(ClockData {
            segments,
            ..measured
        });
        assert_eq!(part(&p, "segments").len(), segments as usize);
        assert_eq!(p.movements().len(), 5);
        assert_eq!(
            score_problems(&serde_json::to_value(p.score().unwrap()).unwrap()),
            Vec::<String>::new()
        );
        assert!(
            p.midi().is_ok() && p.pictures().is_ok() && p.manifest(None).is_ok(),
            "{segments} segments"
        );
        // A number of somebody's own is not called measured.
        let sources = p.manifest(None).unwrap()["sources"].clone();
        assert_eq!(
            sources
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["kind"] == "measured"),
            segments == 39
        );
    }
    for (track, seed) in [(Track::Clock, 5), (Track::Heartbeat, 5)] {
        let other = compose(&Request {
            seed: Some(seed),
            ..Request::new(track)
        })
        .unwrap();
        let usual = piece(track, 1);
        assert_ne!(print(&other), print(&usual));
        assert_ne!(sound(&other), sound(&usual));
    }
}

#[test]
fn the_words_and_the_pictures_follow_the_music() {
    let mut all = composed();
    all.push(piece(Track::Genesis, 1));
    for p in all {
        let marks = p.marks();
        assert!(
            marks.windows(2).all(|m| m[0].t <= m[1].t) && marks[0].t == 0.0,
            "{}",
            p.slug()
        );
        assert!(
            marks
                .iter()
                .all(|m| m.t < p.seconds() && m.text.ends_with('.') && m.short.len() < 60)
        );
        let movements = p.movements();
        assert_eq!(movements[0].start_s, 0.0);
        assert!(movements.windows(2).all(|m| m[0].end_s == m[1].start_s));
        let pictures = p.pictures().unwrap();
        let lasts: f64 = pictures
            .iter()
            .map(|q| q["options"]["duration"].as_f64().unwrap())
            .sum();
        assert!((lasts - p.seconds()).abs() < 1e-6);
        for (q, m) in pictures.iter().zip(movements) {
            let events = q["events"].as_array().unwrap();
            let times: Vec<f64> = events.iter().map(|e| e["t"].as_f64().unwrap()).collect();
            assert!(
                times.windows(2).all(|t| t[0] <= t[1]) && times[0] >= 0.0,
                "{} {}",
                p.slug(),
                m.name
            );
            assert!(
                events.iter().any(|e| e["kind"] != "mark"),
                "{} {} shows nothing",
                p.slug(),
                m.name
            );
        }
        let text = p.captions();
        assert!(text.starts_with("WEBVTT\n\n00:00:00.000 --> "));
        let stamps: Vec<&str> = text
            .lines()
            .filter(|l| l.contains(" --> "))
            .flat_map(|l| l.split(" --> "))
            .collect();
        assert!(stamps.windows(2).all(|s| s[0] <= s[1]), "{text}");
        // Every mark is said: none is hidden by the next one.
        assert_eq!(stamps.len(), 2 * marks.len(), "{}\n{text}", p.slug());
        let m = p.moment();
        assert!(
            (15.0..=60.0).contains(&(m.to_s - m.from_s)) && m.from_s >= 0.0 && m.to_s < p.seconds()
        );
    }
}

/// The words of every track say what they must, and nothing that they must not.
#[test]
fn nothing_is_promised() {
    let mut said = String::new();
    for t in tracks() {
        said.push_str(&json!(t).to_string());
        for v in t.versions {
            let p = piece(t.name, v.number);
            said.push_str(&p.in_words());
            said.push_str(&p.captions());
            // The released manifest of Genesis is as it was released and has no such field: its page and its document say it.
            if t.name == Track::Genesis {
                continue;
            }
            let none = p.manifest(None).unwrap()["claims_not_made"].to_string();
            assert!(
                none.contains("Nothing here is a recording")
                    && none.contains("No effect of this music")
            );
            assert_eq!(none.contains("in a dish"), t.name == Track::Clock);
            assert_eq!(
                none.contains("follows from the rounding"),
                t.name == Track::Clock
            );
            assert_eq!(none.contains("coincidence"), t.name == Track::Heartbeat);
        }
    }
    // The documents, the page and the page to choose from say the same.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let genesis = std::fs::read_to_string(root.join("docs/tracks/1.md")).unwrap();
    assert!(genesis.contains("Nothing here is a recording. No effect of this music"));
    // For Genesis, half of which follows a model, nobody says of all of the album that its times were measured.
    for file in ["README.md", "docs/installation.md", "web/index.html"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(
            !text
                .to_lowercase()
                .contains("what is measured is when things happen"),
            "{file}"
        );
        assert!(text.contains("follows a model"), "{file}");
    }
    for file in [
        "README.md",
        "docs/installation.md",
        "docs/tracks/1.md",
        "docs/tracks/2.md",
        "docs/tracks/3.md",
        "web/index.html",
        "web/README.md",
        "scripts/listen.html",
        "bindings/python/README.md",
        "bindings/wasm/README.md",
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        // "health" stands only where nothing is claimed about it.
        said.push_str(&text.replace("health", ""));
    }
    for word in [
        "heal",
        "therap",
        "miracle",
        "relax",
        "bonding",
        "your baby",
        "unborn",
        "soothe",
        "stimulat",
    ] {
        assert!(!said.to_lowercase().contains(word), "{word}");
    }
    let before = Track::Heartbeat.about().before.unwrap();
    assert!(
        before.contains("heartbeat")
            && Track::Genesis.about().before.is_some()
            && Track::Clock.about().before.is_none()
    );
}

#[test]
fn what_cannot_be_played_is_an_error() {
    for bad in [
        "",
        "[]",
        "3",
        "{}",
        r#"{"track": 4}"#,
        r#"{"track": "drums"}"#,
        r#"{"track": null}"#,
        r#"{"track": "clock", "version": 0}"#,
        r#"{"track": "clock", "version": 4}"#,
        r#"{"track": "clock", "version": 1.5}"#,
        r#"{"track": "clock", "version": "2"}"#,
        r#"{"track": "genesis", "version": 2}"#,
        r#"{"track": "genesis", "seed": 1}"#,
        r#"{"track": "clock", "seed": -1}"#,
        r#"{"track": "clock", "seed": 1e300}"#,
        r#"{"track": "clock", "colour": 3}"#,
        r#"{"track": "heartbeat", "data": {}}"#,
        r#"{"track": "clock", "data": {"human_period_h": 5}}"#,
        r#"{"track": "clock", "data": {"human_period_h": 0, "mouse_period_h": [2, 3], "segments": 39}}"#,
        r#"{"track": "clock", "data": {"human_period_h": 5, "mouse_period_h": [0, 3], "segments": 39}}"#,
        r#"{"track": "clock", "data": {"human_period_h": 5, "mouse_period_h": [2, 3], "segments": 4000000000}}"#,
    ] {
        assert!(Request::from_json(bad).is_err(), "{bad}");
    }
    assert_eq!(
        Request::from_json(r#"{"track": "2", "version": 1.0}"#).unwrap(),
        Request::new(Track::Clock)
    );
    let p = piece(Track::Clock, 1);
    for (from, to) in [
        (-1.0, 5.0),
        (5.0, 5.5),
        (f64::NAN, 9.0),
        (3.0, f64::INFINITY),
        (270.0, 280.0),
        (9.0, 3.0),
    ] {
        assert!(
            p.picture(from, to, "rain").is_err() && p.render_stretch(from, to).is_err(),
            "{from} {to}"
        );
    }
    assert!(piece(Track::Genesis, 1).stream().is_err() && genesis_files(&p).is_err());
    // A scene in which the track cannot be drawn: the error names those in which it can.
    for (track, scene, named) in [
        (Track::Clock, "nonsense", "ladder, orbit, rain"),
        (Track::Clock, "", "ladder, orbit, rain"),
        (Track::Clock, "cells", "ladder, orbit, rain"),
        (Track::Heartbeat, "Rain", "field, pulse, rain"),
        (Track::Genesis, "ladder", "field, rings, cells, pulse"),
    ] {
        let e = piece(track, 1).picture(0.0, 10.0, scene).unwrap_err();
        assert!(
            e.to_string().contains(named) && e.name() == "the scene",
            "{e}"
        );
    }
}

/// Any seed gives a score without a fault, whose files can be written.
#[test]
fn every_seed_gives_a_piece() {
    for track in [Track::Clock, Track::Heartbeat] {
        for version in 1..=3 {
            for seed in (0..40).chain([(1 << 53) - 1]) {
                let p = compose(&Request {
                    version,
                    seed: Some(seed),
                    ..Request::new(track)
                })
                .unwrap();
                assert_eq!(
                    score_problems(&serde_json::to_value(p.score().unwrap()).unwrap()),
                    Vec::<String>::new(),
                    "{} with seed {seed}",
                    p.slug()
                );
                assert!(
                    p.midi().is_ok(),
                    "{} with seed {seed}: {:?}",
                    p.slug(),
                    p.midi().err()
                );
            }
        }
    }
}

/// Track 1 is the released piece, to the byte.
#[test]
fn genesis_is_the_released_file() {
    let files = genesis_files(&piece(Track::Genesis, 1)).unwrap();
    let made = [&files.wav[..], &files.stem_wav, files.score_csv.as_bytes()];
    for ((name, sha), bytes) in RELEASED.iter().zip(made) {
        assert_eq!(&sha256_hex(bytes), sha, "{name}");
    }
    // Its own list calls the same times assumed as the marks do.
    let fixture = include_str!("fixtures/genesis_assumed.csv").lines().skip(1);
    for (row, line) in files
        .score_csv
        .lines()
        .filter(|l| l.contains("-cell stage") && !l.contains(",1-cell"))
        .zip(fixture)
    {
        let (count, kind) = line.split_once(',').unwrap();
        assert!(row.contains(&format!(",{count}-cell stage,")), "{row}");
        assert_eq!(row.contains("(assumed)"), kind == "assumed", "{row}");
    }
}

/// The minutes that the documents name are those of the music.
#[test]
fn the_documents_keep_time() {
    let clock = |t: f64| format!("{}:{:02}", t as u32 / 60, t as u32 % 60);
    for t in tracks() {
        let file = format!("{}/docs/tracks/{}.md", env!("CARGO_MANIFEST_DIR"), t.number);
        let text = std::fs::read_to_string(&file).unwrap();
        let all: Vec<Piece> = t.versions.iter().map(|v| piece(t.name, v.number)).collect();
        for i in 0..all[0].marks().len() {
            let times: Vec<String> = all.iter().map(|p| clock(p.marks()[i].t)).collect();
            let row = format!("\n| {} |", times.join(" | "));
            assert!(text.contains(&row), "{file}: {row}");
        }
        for (p, v) in all.iter().zip(t.versions) {
            let row = format!("| {} | {} | {} |", v.number, v.name, clock(p.seconds()));
            assert!(text.contains(&row), "{file}: {row}");
            // The stretch for a short.
            let m = p.moment();
            let short = format!(
                "{} to {} in version {}",
                clock(m.from_s),
                clock(m.to_s),
                v.number
            );
            assert!(text.contains(&short), "{file}: {short}");
        }
        assert!(
            text.contains(&format!("# {}. {}", t.number, t.title)),
            "{file}"
        );
        assert!(text.contains("by Chethan Dandebala Venkatarama") && text.contains("CC BY 4.0"));
    }
}

/// The player has no function that gives its version, so the manifest holds it as a constant: it must be the one that is built in.
#[test]
fn the_manifest_names_the_player_that_plays() {
    use functional_music_generators::{Piece, Plan, Request};
    let player = Plan::new(&Request::new(Piece::Lofi, 1))
        .and_then(|p| p.manifest(None))
        .unwrap();
    let ours = piece(Track::Clock, 1).manifest(None).unwrap();
    let software = ours["render"]["software"].as_array().unwrap();
    let named = software
        .iter()
        .find(|s| s["name"] == "functional-music-generators")
        .unwrap();
    assert_eq!(named["version"], player["render"]["software"][0]["version"]);
}
