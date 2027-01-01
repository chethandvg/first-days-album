// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! How loud every part of every version is, and the gain that brings the version to its loudness (the numbers in
//! `GAINS_DB` of `src/clock.rs` and `src/heart.rs`):
//!
//! ```bash
//! cargo run --release --example measure            # gains and loudness
//! cargo run --release --example measure -- parts   # every part alone as well; takes some minutes
//! ```

use first_days_album::{Ensemble, Request, SAMPLE_RATE, Stream, Track, compose, tracks};
use functional_music_generators::Meter;

fn loudness(mut stream: Stream) -> Result<(f64, f64, f64), Box<dyn std::error::Error>> {
    let mut meter = Meter::new(SAMPLE_RATE)?;
    let mut block = vec![0.0f32; 2 * SAMPLE_RATE as usize];
    loop {
        let n = stream.fill(&mut block)?;
        if n == 0 {
            break;
        }
        meter.push(&block[..2 * n])?;
    }
    let m = meter.measured()?;
    Ok((m.integrated_lufs, m.true_peak_dbtp, stream.held_back_db()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parts = std::env::args().any(|a| a == "parts");
    for track in tracks().iter().filter(|t| t.name != Track::Genesis) {
        for v in track.versions {
            let piece = compose(&Request {
                version: v.number,
                ..Request::new(track.name)
            })?;
            let (Some(score), Some(band)) = (piece.score(), piece.band()) else {
                continue;
            };
            let seed = score.made_by.seed.unwrap_or(0);
            // Without the number that is written down, it is found again.
            let mut band = Ensemble {
                gain_db: None,
                ..band.clone()
            };
            let stream = Stream::of_score(score, &band, seed, SAMPLE_RATE)?;
            let gain = stream.gain_db();
            let (lufs, peak, held) = loudness(stream)?;
            println!(
                "{} gain {gain:.2} dB, {lufs:.2} LUFS, true peak {peak:.2} dBTP, held back {held:.2} dB, {:.1} s",
                piece.slug(),
                piece.seconds()
            );
            if parts {
                band.gain_db = Some(gain);
                for p in &score.parts {
                    match loudness(Stream::parts_of_score(
                        score,
                        &band,
                        seed,
                        SAMPLE_RATE,
                        &[&p.name],
                    )?) {
                        Ok((lufs, _, _)) => {
                            println!("  {:9} {:5} notes {lufs:6.1} LUFS", p.name, p.notes.len())
                        }
                        Err(e) => println!("  {:9} {e}", p.name),
                    }
                }
            }
        }
    }
    Ok(())
}
