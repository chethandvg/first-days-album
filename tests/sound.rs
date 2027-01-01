// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The sound of tracks 2 and 3, played from beginning to end: its loudness, its peaks, that it begins at once and has no hole,
//! that it climbs and comes to an end, and that every run gives the same samples.

use audio_safety_math::LoudnessMeter;
use first_days_album::{Piece, Request, SAMPLE_RATE, Track, compose, genesis_files};
use functional_music_generators::Meter;
use serde_json::Value;

const SECOND: usize = SAMPLE_RATE as usize;

/// The most that the momentary loudness (400 ms, ITU-R BS.1770) rises within half a second to a loud place, one that is 5 LU
/// above the loudness of the whole, in LU, with the second at which it does; and how far its highest value lies above the whole.
fn sudden(meter: &LoudnessMeter) -> (f64, f64, f64) {
    let (m, whole) = (meter.momentary().unwrap(), meter.integrated().unwrap());
    let mut most = (0.0, 0.0);
    for i in 1..m.len() {
        let low = m[i.saturating_sub(5)..i]
            .iter()
            .copied()
            .fold(f64::MAX, f64::min);
        if m[i] > whole + 5.0 && m[i] - low > most.0 {
            most = (m[i] - low, 0.1 * i as f64);
        }
    }
    let top = m.iter().copied().fold(f64::MIN, f64::max);
    (most.0, most.1, top - whole)
}

/// The loudness of every second in dB, and what the whole measures.
fn played(piece: &Piece) -> (Vec<f64>, f64, f64) {
    let mut stream = piece.stream().unwrap();
    let mut meter = Meter::new(SAMPLE_RATE).unwrap();
    let mut moments = LoudnessMeter::new(&[1.0, 1.0], SAMPLE_RATE).unwrap();
    let mut block = vec![0.0f32; 2 * SECOND];
    let mut seconds = Vec::new();
    loop {
        let n = stream.fill(&mut block).unwrap();
        if n == 0 {
            break;
        }
        assert!(block[..2 * n].iter().all(|v| v.is_finite()));
        meter.push(&block[..2 * n]).unwrap();
        moments.push(&block[..2 * n]).unwrap();
        let power = block[..2 * n]
            .iter()
            .map(|v| f64::from(*v).powi(2))
            .sum::<f64>()
            / (2 * n) as f64;
        seconds.push(10.0 * (power + 1e-12).log10());
    }
    // docs/installation.md names the most that a moment is louder than the average.
    let (rise, at, top) = sudden(&moments);
    let name = piece.slug();
    println!("{name}: rises {rise:.1} LU at {at:.1} s, at most {top:.1} LU above the average");
    assert!(
        rise < 20.0 && top <= 8.0,
        "{name}: {rise} LU at {at} s, {top}"
    );
    let m = meter.measured().unwrap();
    (seconds, m.integrated_lufs, m.true_peak_dbtp)
}

fn mean(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|d| 10f64.powf(d / 10.0)).sum::<f64>() / x.len() as f64).log10()
}

fn sounds_right(track: Track) {
    for version in 1..=3 {
        let piece = compose(&Request {
            version,
            ..Request::new(track)
        })
        .unwrap();
        let (seconds, lufs, peak) = played(&piece);
        let name = piece.slug();
        assert!((lufs + 20.0).abs() < 0.1, "{name}: {lufs} LUFS");
        assert!(peak <= -1.0, "{name}: {peak} dBTP");
        assert_eq!(seconds.len(), piece.seconds().ceil() as usize, "{name}");
        // It is there from its first second, and no second before the last fade falls into silence.
        let fade = piece.band().unwrap().fades.out_s as usize + 1;
        let body = &seconds[..seconds.len() - fade];
        assert!(seconds[0] > -45.0, "{name} begins at {} dB", seconds[0]);
        let quietest = body.iter().copied().fold(0.0, f64::min);
        assert!(quietest > -45.0, "{name} falls to {quietest} dB");
        // A climb: the loudest movement comes after a softer beginning and before a softer end.
        let of = |i: usize| {
            let m = &piece.movements()[i];
            mean(&seconds[m.start_s as usize..(m.end_s as usize).min(seconds.len())])
        };
        let all: Vec<f64> = (0..piece.movements().len()).map(of).collect();
        let top = all.iter().copied().fold(f64::MIN, f64::max);
        assert!(
            top == all[2] && top > all[0] + 3.0 && top > all[all.len() - 1] + 1.5,
            "{name}: {all:?}"
        );
        let last = seconds[seconds.len() - 1];
        assert!(last < -45.0, "{name} ends at {last} dB");
    }
}

#[test]
fn the_clock_sounds_right() {
    sounds_right(Track::Clock);
}

#[test]
fn the_heartbeat_sounds_right() {
    sounds_right(Track::Heartbeat);
}

/// Genesis has one sudden loud place, which the page and the guide for a room name: at 0:36, after near silence.
#[test]
fn genesis_has_one_sudden_loud_place_and_it_is_told() {
    let piece = compose(&Request::new(Track::Genesis)).unwrap();
    let wav = genesis_files(&piece).unwrap().wav;
    let mut meter = LoudnessMeter::new(&[1.0, 1.0], SAMPLE_RATE).unwrap();
    for bytes in wav[44..].chunks(1 << 18) {
        let samples: Vec<f32> = bytes
            .chunks_exact(2)
            .map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_767.0)
            .collect();
        meter.push(&samples).unwrap();
    }
    let (rise, at, top) = sudden(&meter);
    println!("genesis: rises {rise:.1} LU at {at:.1} s, at most {top:.1} LU above the average");
    assert!(
        rise > 40.0 && (at - 36.0).abs() < 0.6,
        "{rise} LU at {at} s"
    );
    assert!((top - 12.0).abs() < 0.5, "{top} LU");
    let guide =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/installation.md"))
            .unwrap();
    for text in [&guide, Track::Genesis.about().before.unwrap()] {
        assert!(
            text.contains("0:36") && text.contains("near silence"),
            "{text}"
        );
    }
    assert!(guide.contains("12 LU above") && guide.contains("at most 8 LU above"));
}

/// A stretch of every version, as the SHA-256 of its WAV file: what it was when the file was written, and what the other
/// languages have to give too. `UPDATE_FINGERPRINTS=1` writes it anew, after a change of the sound that was meant.
#[test]
fn the_sound_is_what_it_was() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fingerprints.json"
    );
    let mut file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let update = std::env::var_os("UPDATE_FINGERPRINTS").is_some();
    let sounds = file["sounds"].as_array_mut().unwrap();
    assert_eq!(sounds.len(), 8);
    for sound in sounds {
        let piece = compose(&Request::from_json(&sound["request"].to_string()).unwrap()).unwrap();
        let at = |i: usize| sound["stretch_s"][i].as_f64().unwrap();
        let sha = piece.fingerprint(at(0), at(1)).unwrap();
        if update {
            sound["sha256"] = sha.into();
        } else {
            assert_eq!(sound["sha256"], sha, "{}", sound["request"]);
        }
    }
    if update {
        std::fs::write(path, serde_json::to_string_pretty(&file).unwrap() + "\n").unwrap();
    }
}
