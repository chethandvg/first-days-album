// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The command, called as a person calls it. Films need visuals-core and ffmpeg, so only their wrong calls are tested here.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn call(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_first-days"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// What a call writes to standard output, and its exit status.
fn said(args: &[&str]) -> (String, i32) {
    let out = call(args);
    (
        String::from_utf8(out.stdout).unwrap(),
        out.status.code().unwrap(),
    )
}

/// A new, empty folder of this test's own.
fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if path.exists() {
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn it_lists_the_tracks_and_says_first_what_is_heard_in_them() {
    let (list, status) = said(&["list"]);
    assert_eq!(status, 0);
    for word in [
        "Genesis",
        "Thirty-nine",
        "First heartbeat",
        "Before you listen: This track is about the heartbeat of human embryos",
        "version 3  Cinematic",
        "called heartbeat",
    ] {
        assert!(list.contains(word), "{word}: {list}");
    }
    let json: Value = serde_json::from_str(&said(&["list", "--json"]).0).unwrap();
    assert_eq!(json[1]["versions"].as_array().unwrap().len(), 3);
    for args in [&["help"][..], &[], &["render", "--help"]] {
        assert!(said(args).0.contains("Exit status: 0 done"), "{args:?}");
    }
    let version = format!("first-days {}\n", env!("CARGO_PKG_VERSION"));
    for args in [&["--version"][..], &["-V"]] {
        assert_eq!(said(args), (version.clone(), 0));
    }
    assert!(said(&["help"]).0.starts_with(&version));
}

/// The whole way of a track with data of one's own: it is written, it passes, and every kind of damage is found.
#[test]
fn a_folder_passes_until_something_in_it_is_changed() {
    let at = folder("clock");
    let data = at.join("data.json");
    // As Windows PowerShell writes it, with a byte order mark.
    let text = "\u{feff}{\"human_period_h\": 5.5, \"mouse_period_h\": [2, 3], \"segments\": 35}";
    fs::write(&data, text).unwrap();
    let out = at.join("out");
    let out = out.to_str().unwrap();
    let args = ["render", "2", "--version", "3", "--seed", "4", "--data"];
    let (text, status) = said(&[&args[..], &[data.to_str().unwrap(), "--out", out]].concat());
    assert_eq!(status, 0);
    assert!(text.contains("7 files"), "{text}");
    let (report, status) = said(&["check", out]);
    assert_eq!(status, 0, "{report}");
    assert!(report.ends_with("PASS\n") && !report.contains("WRONG"));

    let slug = fs::read_dir(out)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .find_map(|f| f.strip_suffix(".record.json").map(str::to_owned))
        .unwrap();
    let file = |end: &str| Path::new(out).join(format!("{slug}.{end}"));

    // A film takes a sound that is there only when it is the sound of this very piece, and says so before anything is drawn.
    let wav = file("wav");
    let film = |seed: &str| {
        let args = ["film", "2", "--version", "3", "--seed", seed, "--data"];
        let more = [data.to_str().unwrap(), "--sound", wav.to_str().unwrap()];
        let last = ["--visuals", "nothing-here", "--out", "f.mp4"];
        let out = call(&[&args[..], &more, &last].concat());
        let text = String::from_utf8(out.stderr).unwrap();
        (out.status.code().unwrap(), text)
    };
    let (status, text) = film("5");
    assert!(
        status == 2 && text.contains("is not the sound of clock-3"),
        "{text}"
    );
    let (status, text) = film("4");
    assert!(status == 1 && text.contains("nothing-here"), "{text}");

    let wrong_with = |what: &str| {
        let (report, status) = said(&["check", out]);
        assert_eq!(status, 1, "{what}: {report}");
        let found = report
            .lines()
            .any(|l| l.starts_with("WRONG") && l.contains(what));
        assert!(found && report.ends_with("FAIL\n"), "{what}: {report}");
    };
    // One sample in the middle, half a sentence, a file that is gone.
    for (end, change) in [
        (
            "wav",
            (|b: &mut Vec<u8>| b[9_000_000] ^= 1) as fn(&mut Vec<u8>),
        ),
        ("manifest.json", |b| b.truncate(b.len() / 2)),
        ("vtt", |b| b.push(b' ')),
    ] {
        let whole = fs::read(file(end)).unwrap();
        let mut changed = whole.clone();
        change(&mut changed);
        fs::write(file(end), &changed).unwrap();
        wrong_with(end);
        fs::write(file(end), &whole).unwrap();
    }
    let score = fs::read(file("score.json")).unwrap();
    fs::remove_file(file("score.json")).unwrap();
    wrong_with("score.json");
    fs::write(file("score.json"), score).unwrap();

    // A record that says another thing: a changed hash, a seed that makes another piece, a path that leads out of the folder.
    let record: Value = serde_json::from_slice(&fs::read(file("record.json")).unwrap()).unwrap();
    for (pointer, value) in [
        ("/files/0/sha256", json!("0".repeat(64))),
        ("/request/seed", json!(5)),
        ("/files/0/path", json!("../data.json")),
    ] {
        let mut other = record.clone();
        *other.pointer_mut(pointer).unwrap() = value;
        fs::write(file("record.json"), other.to_string()).unwrap();
        let out = call(&["check", out]);
        assert_eq!(out.status.code(), Some(1), "{pointer}");
    }
    fs::write(file("record.json"), record.to_string()).unwrap();
    // Nothing of the check stays behind.
    assert_eq!(fs::read_dir(out).unwrap().count(), 7);
}

#[test]
fn a_wrong_call_says_what_is_wrong_and_ends_with_2() {
    let at = folder("wrong");
    let out = at.to_str().unwrap();
    let odd = at.join("odd.json");
    fs::write(&odd, "{\"human_period_h\": 5}").unwrap();
    let odd = odd.to_str().unwrap();
    // The length of the first version of the clock, but not its sound.
    let other = at.join("other.wav");
    let mut bytes = b"RIFF".to_vec();
    bytes.resize(44 + 4 * 12_068_700, 0);
    fs::write(&other, &bytes).unwrap();
    let other = other.to_str().unwrap();
    let film = ["film", "clock", "--visuals", "nothing-here", "--out"];
    let with = |more: &[&'static str]| [&film[..], more].concat();
    for (args, why) in [
        (&["play"][..], "there is no command"),
        (&["render", "clock"], "--out"),
        (&["render", "--out", out], "name a track"),
        (&["render", "drums", "--out", out], "genesis"),
        (
            &["render", "clock", "genesis", "--out", out],
            "only a track",
        ),
        (
            &["render", "clock", "--version", "4", "--out", out],
            "1 to 3",
        ),
        (
            &["render", "clock", "--version", "one", "--out", out],
            "whole number",
        ),
        (
            &["render", "clock", "--seed", "-1", "--out", out],
            "whole number",
        ),
        (
            &["render", "genesis", "--seed", "1", "--out", out],
            "Genesis",
        ),
        (
            &["render", "heartbeat", "--data", odd, "--out", out],
            "mouse_period_h",
        ),
        (
            &["render", "clock", "--data", "none.json", "--out", out],
            "cannot be read",
        ),
        (&["render", "clock", "--out"], "needs a value"),
        (&["render", "clock", "--out", out, "--out", out], "twice"),
        (&["render", "clock", "--colour", "red"], "no option"),
        (
            &["render", "clock", "--size", "640x360", "--out", out],
            "no meaning here",
        ),
        (
            &["render", "all", "--version", "2", "--out", out],
            "no meaning here",
        ),
        (
            &["film", "clock", "--size", "big", "--out", "f.mp4"],
            "two even numbers",
        ),
        (&["short", "clock", "--from", "5", "--out", "f.mp4"], "both"),
        (
            &[
                "short", "clock", "--from", "5", "--to", "9", "--out", "f.mp4",
            ],
            "15 to 60",
        ),
        (
            &[
                "short", "clock", "--from", "nan", "--to", "9", "--out", "f.mp4",
            ],
            "a number",
        ),
        (
            &with(&["f.mp4", "--sound", "none.wav"]),
            "none.wav cannot be read",
        ),
        (
            &["film", "clock", "--sound", other, "--out", "f.mp4"],
            "is not the sound of clock-1",
        ),
        (
            &["film", "genesis", "--sound", odd, "--out", "f.mp4"],
            "is not the sound of genesis",
        ),
        (&with(&["film"]), "end in .mp4"),
        (&with(&["f.wav"]), "end in .mp4"),
        (&["short", "clock", "--out", "clip"], "end in .mp4"),
        (&with(&["f.mp4", "--fps", "500"]), "from 1 to 60"),
        (&with(&["f.mp4", "--fps", "0"]), "from 1 to 60"),
        (
            &["short", "clock", "--fps", "61", "--out", "f.mp4"],
            "from 1 to 60",
        ),
        (
            &["short", "clock", "--fps", "29.97", "--out", "f.mp4"],
            "whole number",
        ),
        (&["check"], "name the folder"),
        (&["list", "clock"], "no name"),
    ] {
        let out = call(args);
        let text = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {text}");
        assert!(text.contains(why), "{args:?}: {text}");
        assert!(!text.contains("panicked"), "{text}");
    }
    // What is not the call's fault ends with 1.
    for args in [
        &["check", out][..],
        &["check", "a folder that is not there"],
        &[
            "short",
            "clock",
            "--visuals",
            "nothing-here",
            "--out",
            "f.mp4",
        ],
        &[
            "film",
            "clock",
            "--ffmpeg",
            "nothing-here",
            "--visuals",
            "nothing-here",
            "--out",
            "f.mp4",
        ],
    ] {
        assert_eq!(call(args).status.code(), Some(1), "{args:?}");
    }
}
