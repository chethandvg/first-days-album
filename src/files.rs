// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The files of a track: the sound, the manifest, the score, the band, a MIDI file, the captions, and a record that ties them
//! together by their hashes; and the check that makes them all again and compares.

use crate::album::{Composition, Music, Piece, Request, SAMPLE_RATE, compose};
use crate::genesis::RELEASED;
use crate::picture::{AUTHOR, LICENCE};
use crate::track::Track;
use crate::{AlbumError, Result, VERSION};
use functional_music_generators::{Measured, Meter, Rendered, WavWriter, wav_header, write_wav};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sonification_core::{MidiSettings, manifest_to_midi, score_to_midi};
use std::fs;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// The `schema` field of a record.
pub const RECORD_SCHEMA: &str = "album-record@1";

/// A file of a track, as its record names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRecord {
    /// Its name in the folder.
    pub path: String,
    /// Its length in bytes.
    pub bytes: u64,
    /// Its SHA-256 as 64 hexadecimal digits.
    pub sha256: String,
}

/// What ties the files of a track together: what was asked for, with which programs it was made, how loud it is, and the hash
/// of every file. [`check_folder`] reads it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Record {
    /// [`RECORD_SCHEMA`].
    pub schema: String,
    /// The title and the version.
    pub title: String,
    /// Who made it.
    pub creator: String,
    /// The licence of the music, the film, the score, the manifest and this record.
    pub licence: String,
    /// What was asked for; it is composed again from it.
    pub request: Request,
    /// The programs and their versions.
    pub software: Value,
    /// The length in seconds.
    pub seconds: f64,
    /// What the sound measures.
    pub measured: Value,
    /// Every other file in the folder.
    pub files: Vec<FileRecord>,
}

/// One comparison of [`check_folder`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// What was compared.
    pub what: String,
    /// Whether it is as it should be.
    pub ok: bool,
}

/// The result of [`check_folder`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Whether everything is as it should be.
    pub pass: bool,
    /// Every comparison.
    pub lines: Vec<Line>,
}

/// A SHA-256 as 64 hexadecimal digits.
///
/// ```
/// let empty = first_days_album::sha256_hex(b"");
/// assert_eq!(&empty[..16], "e3b0c44298fc1c14");
/// ```
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The files of Genesis as its own package makes them.
#[derive(Debug, Clone)]
pub struct GenesisFiles {
    /// The whole piece, `genesis.wav`.
    pub wav: Vec<u8>,
    /// Its notes alone, `genesis_events.wav`, which the manifest describes.
    pub stem_wav: Vec<u8>,
    /// `genesis_manifest.json`, a `sonification-manifest/0.1-draft`.
    pub manifest_json: String,
    /// `genesis_piece.json`, the record that its own `check` reads.
    pub record_json: String,
    /// `genesis_score.csv`.
    pub score_csv: String,
}

/// Renders the released piece. It takes about 12 seconds and 700 MB of memory; the bytes are those of the release.
pub fn genesis_files(piece: &Piece) -> Result<GenesisFiles> {
    let Music::Released(piece) = &piece.music else {
        return Err(AlbumError::other("Genesis", "this is another track"));
    };
    let r = fertilization_sonification::render(piece)?;
    Ok(GenesisFiles {
        wav: r.wav,
        stem_wav: r.stem_wav,
        manifest_json: r.manifest_json,
        record_json: r.record.to_json()?,
        score_csv: fertilization_sonification::score_csv(&piece.score),
    })
}

/// The bytes before the samples in a plain WAV file.
const HEADER: usize = 44;

/// The samples behind the header of a 16-bit WAV file.
fn samples_of(bytes: &[u8]) -> impl Iterator<Item = f32> {
    let pairs = bytes.chunks_exact(2);
    pairs.map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_767.0)
}

/// What a finished 16-bit stereo WAV file with a plain header measures.
fn measured(wav: &[u8]) -> Result<Option<Measured>> {
    let mut meter = Meter::new(SAMPLE_RATE)?;
    let mut block = Vec::new();
    for bytes in wav[HEADER..].chunks(1 << 16) {
        block.clear();
        block.extend(samples_of(bytes));
        meter.push(&block)?;
    }
    Ok(meter.measured().ok())
}

/// Files that are written into a folder, each with its hash.
struct Folder<'a> {
    at: &'a Path,
    files: Vec<FileRecord>,
}

impl Folder<'_> {
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<()> {
        fs::write(self.at.join(name), bytes).map_err(|e| AlbumError::other(name, e))?;
        self.files.push(FileRecord {
            path: name.to_owned(),
            bytes: bytes.len() as u64,
            sha256: sha256_hex(bytes),
        });
        Ok(())
    }
}

fn text(value: &impl Serialize) -> Result<String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| AlbumError::other("JSON", e))?;
    Ok(text + "\n")
}

impl Composition {
    /// The small files that need no sound.
    fn papers(&self, piece: &Piece) -> Result<Vec<(&'static str, Vec<u8>)>> {
        Ok(vec![
            ("score.json", text(&self.score)?.into_bytes()),
            ("band.json", text(&self.band)?.into_bytes()),
            ("mid", piece.midi()?),
            ("vtt", piece.captions().into_bytes()),
        ])
    }
}

impl Piece {
    /// The notes as a standard MIDI file: just intervals stay just, by pitch bend. That of Genesis is made from its
    /// manifest; it has the notes and not the sounds that go on, and it takes as long as rendering the piece.
    ///
    /// ```
    /// use first_days_album::{Request, Track, compose};
    ///
    /// assert_eq!(&compose(&Request::new(Track::Clock))?.midi()?[..4], b"MThd");
    /// # Ok::<(), first_days_album::AlbumError>(())
    /// ```
    pub fn midi(&self) -> Result<Vec<u8>> {
        let settings = MidiSettings::default();
        match &self.music {
            Music::Composed(c) => Ok(score_to_midi(&c.score.to_json(), &settings)?),
            Music::Released(_) => Ok(manifest_to_midi(
                &genesis_files(self)?.manifest_json,
                &settings,
            )?),
        }
    }

    /// Plays the piece into `out` as a 16-bit stereo WAV file and measures it. `name` is what the answer calls the file;
    /// `progress` hears the share that is done, from 0 to 1. Genesis cannot say how far it is: it goes from 0 to 1 at once.
    pub fn render(
        &self,
        name: &str,
        out: &mut impl Write,
        mut progress: impl FnMut(f64),
    ) -> Result<Rendered> {
        match &self.music {
            Music::Composed(_) => Ok(write_wav(&mut self.stream()?, name, out, progress)?),
            Music::Released(_) => {
                let wav = genesis_files(self)?.wav;
                out.write_all(&wav)
                    .map_err(|e| AlbumError::other("writing", e))?;
                progress(1.0);
                released_file(name, &wav)
            }
        }
    }

    /// A stretch of the piece as a WAV file, with a short fade at both ends: the sound of a short film. It is as loud as in
    /// the whole piece.
    pub fn render_stretch(&self, from_s: f64, to_s: f64) -> Result<Vec<u8>> {
        self.stretch(from_s, to_s)?;
        let rate = f64::from(SAMPLE_RATE);
        let (from, to) = ((from_s * rate).round() as u64, (to_s * rate).round() as u64);
        let mut samples: Vec<f32> = Vec::with_capacity(2 * (to - from) as usize);
        match &self.music {
            Music::Composed(_) => {
                let mut stream = self.stream()?;
                stream.skip(from)?;
                let mut block = vec![0.0f32; 2 * SAMPLE_RATE as usize];
                while samples.len() < 2 * (to - from) as usize {
                    let left = (2 * (to - from) as usize - samples.len()).min(block.len());
                    let n = stream.fill(&mut block[..left])?;
                    if n == 0 {
                        break;
                    }
                    samples.extend(&block[..2 * n]);
                }
            }
            Music::Released(_) => {
                let wav = genesis_files(self)?.wav;
                let last = (HEADER + 4 * to as usize).min(wav.len());
                samples.extend(samples_of(&wav[HEADER + 4 * from as usize..last]));
            }
        }
        let frames = samples.len() / 2;
        for (i, frame) in samples.chunks_exact_mut(2).enumerate() {
            let near = |edge: usize, seconds: f64| (edge as f64 / (seconds * rate)).min(1.0);
            let gain = (near(i, 0.15) * near(frames - i, 0.8)) as f32;
            frame.iter_mut().for_each(|v| *v *= gain);
        }
        let mut wav = wav_header(frames as u64, SAMPLE_RATE)?;
        WavWriter::new(self.composition().map_or(0, |c| c.seed)).frames(&samples, &mut wav);
        Ok(wav)
    }

    /// The SHA-256 of a stretch's WAV file ([`Piece::render_stretch`]): the same in Rust, Python and JavaScript, so that whoever
    /// plays the piece can see that it is the same music.
    pub fn fingerprint(&self, from_s: f64, to_s: f64) -> Result<String> {
        Ok(sha256_hex(&self.render_stretch(from_s, to_s)?))
    }

    /// Whether a WAV file is the sound of this very piece, as [`Piece::render`] writes it. For tracks 2 and 3 its length and its
    /// first ten seconds are compared with the piece, for Genesis its hash. The error says what is wrong with it.
    pub fn check_sound(&self, file: &Path) -> Result<()> {
        let wrong =
            |what: String| AlbumError::other("the sound", format!("{} {what}", file.display()));
        let unread = |e: std::io::Error| wrong(format!("cannot be read: {e}"));
        let same = match &self.music {
            Music::Released(_) => sha256_hex(&fs::read(file).map_err(unread)?) == RELEASED[0].1,
            Music::Composed(c) => {
                let input = fs::File::open(file).map_err(unread)?;
                let long = input.metadata().map_err(unread)?.len();
                let mut stream = self.stream()?;
                let mut wanted = wav_header(stream.frames(), SAMPLE_RATE)?;
                let mut block = vec![0.0f32; 20 * SAMPLE_RATE as usize];
                let frames = stream.fill(&mut block)?;
                WavWriter::new(c.seed).frames(&block[..2 * frames], &mut wanted);
                let mut found = Vec::new();
                let mut start = input.take(wanted.len() as u64);
                start.read_to_end(&mut found).map_err(unread)?;
                long == HEADER as u64 + 4 * stream.frames() && found == wanted
            }
        };
        if same {
            return Ok(());
        }
        Err(wrong(format!(
            "is not the sound of {} with these settings, as `first-days render` writes it",
            self.slug()
        )))
    }

    /// Writes all files of the piece into a folder, which is made if it is not there: the sound, the manifest, the score, the
    /// band, a MIDI file, the captions, and the record, which is also what comes back. The record is the last one written, so
    /// a folder that has one is complete.
    pub fn write_folder(&self, folder: &Path, progress: impl FnMut(f64)) -> Result<Record> {
        fs::create_dir_all(folder).map_err(|e| AlbumError::other("the folder", e))?;
        let slug = self.slug();
        let mut to = Folder {
            at: folder,
            files: Vec::new(),
        };
        let rendered = match &self.music {
            Music::Composed(c) => {
                let name = format!("{slug}.wav");
                let file = fs::File::create(folder.join(&name))
                    .map_err(|e| AlbumError::other(&name, e))?;
                let mut out = BufWriter::new(file);
                let rendered = self.render(&name, &mut out, progress)?;
                out.flush().map_err(|e| AlbumError::other(&name, e))?;
                to.files.push(FileRecord {
                    path: name,
                    bytes: rendered.bytes,
                    sha256: rendered.sha256.clone(),
                });
                for (ending, bytes) in c.papers(self)? {
                    to.write(&format!("{slug}.{ending}"), &bytes)?;
                }
                let score = to.files.iter().find(|f| f.path.ends_with(".score.json"));
                let score = score.map(|f| (f.path.clone(), f.sha256.clone()));
                let score = score
                    .as_ref()
                    .map(|(path, sha)| (path.as_str(), sha.as_str()));
                let manifest = text(&self.manifest_with(Some(&rendered), score)?)?;
                to.write(&format!("{slug}.manifest.json"), manifest.as_bytes())?;
                rendered
            }
            Music::Released(_) => {
                let files = genesis_files(self)?;
                to.write("genesis.wav", &files.wav)?;
                to.write("genesis_events.wav", &files.stem_wav)?;
                to.write("genesis_manifest.json", files.manifest_json.as_bytes())?;
                to.write("genesis_piece.json", files.record_json.as_bytes())?;
                to.write("genesis_score.csv", files.score_csv.as_bytes())?;
                to.write(
                    "genesis.mid",
                    &manifest_to_midi(&files.manifest_json, &MidiSettings::default())?,
                )?;
                to.write("genesis.vtt", self.captions().as_bytes())?;
                released_file("genesis.wav", &files.wav)?
            }
        };
        let record = Record {
            schema: RECORD_SCHEMA.to_owned(),
            title: if self.track() == Track::Genesis {
                self.title().to_owned()
            } else {
                format!("{}, version {}", self.title(), self.request().version)
            },
            creator: AUTHOR.to_owned(),
            licence: LICENCE.to_owned(),
            request: *self.request(),
            software: json!({ "name": env!("CARGO_PKG_NAME"), "version": VERSION }),
            seconds: rendered.frames as f64 / f64::from(SAMPLE_RATE),
            measured: json!(rendered.measured),
            files: to.files,
        };
        let name = format!("{slug}.record.json");
        fs::write(folder.join(&name), text(&record)?).map_err(|e| AlbumError::other(&name, e))?;
        Ok(record)
    }
}

fn released_file(name: &str, wav: &[u8]) -> Result<Rendered> {
    Ok(Rendered {
        path: name.to_owned(),
        bytes: wav.len() as u64,
        sha256: sha256_hex(wav),
        frames: (wav.len() - HEADER) as u64 / 4,
        measured: measured(wav)?,
    })
}

/// Checks the folder that [`Piece::write_folder`] wrote: every file has the hash that the record names, and composing and
/// rendering the record's request again gives the same files, byte for byte. For Genesis its own check runs too, and the sound,
/// its notes and its score are compared with the released files. The folder may hold more than one track.
///
/// It takes as long as rendering. What is wrong stands in the report; an error is only a folder without a record, or a file
/// that cannot be read.
pub fn check_folder(folder: &Path) -> Result<Report> {
    let mut lines = Vec::new();
    let mut records = Vec::new();
    let entries = fs::read_dir(folder).map_err(|e| AlbumError::other("the folder", e))?;
    for entry in entries {
        let path = entry
            .map_err(|e| AlbumError::other("the folder", e))?
            .path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".record.json") {
            records.push((name, path));
        }
    }
    records.sort();
    if records.is_empty() {
        return Err(AlbumError::other(
            "the folder",
            format!("{} has no file that ends in .record.json", folder.display()),
        ));
    }
    for (name, path) in records {
        let said = fs::read_to_string(&path).map_err(|e| AlbumError::other(&name, e))?;
        let said: Value = serde_json::from_str(&said).map_err(|e| AlbumError::other(&name, e))?;
        if said["schema"] != RECORD_SCHEMA {
            return Err(AlbumError::new(
                &name,
                format!("a record with the schema {RECORD_SCHEMA}"),
                &said["schema"],
            ));
        }
        check_one(folder, &name, &said, &mut lines)?;
    }
    Ok(Report {
        pass: lines.iter().all(|l| l.ok),
        lines,
    })
}

fn check_one(folder: &Path, name: &str, said: &Value, lines: &mut Vec<Line>) -> Result<()> {
    let mut line = |what: String, ok: bool| lines.push(Line { what, ok });
    let request = Request::from_json(&said["request"].to_string())?;
    let piece = compose(&request)?;
    let files: Vec<FileRecord> =
        serde_json::from_value(said["files"].clone()).map_err(|e| AlbumError::other(name, e))?;
    for f in &files {
        // A name from a file must not lead out of the folder.
        if Path::new(&f.path).components().count() != 1 || f.path.contains(['/', '\\', ':']) {
            return Err(AlbumError::new(
                name,
                "a record of files in its own folder",
                format!("{:?}", f.path),
            ));
        }
        let path = folder.join(&f.path);
        if !path.exists() {
            line(format!("{}: it is missing", f.path), false);
            continue;
        }
        let bytes = fs::read(path).map_err(|e| AlbumError::other(&f.path, e))?;
        line(
            format!("{}: the file that the record names", f.path),
            bytes.len() as u64 == f.bytes && sha256_hex(&bytes) == f.sha256,
        );
    }
    // Everything once more, into a place of its own.
    let again = Scratch::new(folder, ".check")?;
    let made = piece.write_folder(again.path(), |_| {})?;
    let listed: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    line(
        format!("{name}: the files that belong to the track"),
        made.files
            .iter()
            .map(|f| f.path.as_str())
            .eq(listed.iter().copied()),
    );
    for f in &made.files {
        let same = files.iter().any(|g| g == f);
        line(
            format!("{}: composed and rendered again, the same bytes", f.path),
            same,
        );
    }
    let fresh: Value =
        serde_json::from_str(&text(&made)?).map_err(|e| AlbumError::other(name, e))?;
    line(format!("{name}: the record itself"), fresh == *said);
    if request.track == Track::Genesis {
        for (path, sha) in RELEASED {
            line(
                format!("{path}: the released file"),
                files.iter().any(|f| f.path == path && f.sha256 == sha),
            );
        }
        let read = |name: &str| fs::read(folder.join(name)).map_err(|e| AlbumError::other(name, e));
        let words =
            |name: &str| Ok::<_, AlbumError>(String::from_utf8_lossy(&read(name)?).into_owned());
        let own = fertilization_sonification::Record::from_json(
            &words("genesis_piece.json").unwrap_or_default(),
        )
        .and_then(|record| {
            Ok(fertilization_sonification::check(
                &record,
                &words("genesis_manifest.json").unwrap_or_default(),
                &read("genesis_events.wav").unwrap_or_default(),
                &read("genesis.wav").unwrap_or_default(),
            )?
            .pass)
        });
        line(
            "genesis_piece.json: the check of its own package".to_owned(),
            own.unwrap_or(false),
        );
    }
    Ok(())
}

/// A folder of our own that is gone when it is no longer needed; the command uses it too.
#[doc(hidden)]
#[derive(Debug)]
pub struct Scratch(PathBuf);

impl Scratch {
    /// A new one inside a folder, which is made if it is not there.
    pub fn new(inside: &Path, name: &str) -> Result<Self> {
        let path = inside.join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(&path).map_err(|e| {
            AlbumError::other("the folder for a while", format!("{}: {e}", path.display()))
        })?;
        Ok(Self(path))
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // What cannot be deleted now is only in the way; the work itself is done.
        let _ = fs::remove_dir_all(&self.0);
    }
}
