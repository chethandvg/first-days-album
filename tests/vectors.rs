// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! Golden-vector tests. The Python and WebAssembly bindings check the same files, so all three implementations give the same
//! answers.

use first_days_album::{Request, compose};
use golden_vectors::Outcome;
use serde_json::Value;

/// Maps each vector's `fn` name to this crate's implementation.
fn dispatch(name: &str, args: &[Value]) -> Outcome {
    match name {
        "data_notes" => {
            let layer = args[1].as_str().expect("a layer");
            let notes = Request::from_json(&args[0].to_string())
                .and_then(|r| compose(&r)?.data_notes(layer));
            Outcome::from(notes.map(|n| serde_json::to_value(n).expect("notes are JSON")))
        }
        _ => Outcome::unknown(name, args),
    }
}

#[test]
fn golden_vectors() {
    golden_vectors::check_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/vectors"), dispatch);
}
