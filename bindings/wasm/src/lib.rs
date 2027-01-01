// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! WebAssembly bindings for `first-days-album`. Every function keeps the Rust name; the methods of `Piece` become functions of
//! a request (`Piece::score` is `score`), and `Piece::stream` is the class `Stream`. A request is a plain object or its JSON
//! text; what comes back are plain objects, files are `Uint8Array`s, and sound goes into a `Float32Array` (left, right, left,
//! right ...). Whatever cannot be played throws an `Error`.

use first_days_album_rs as imp;
use serde::Serialize;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = JSON, js_name = parse)]
    fn json_parse(text: &str) -> JsValue;
    #[wasm_bindgen(catch, js_namespace = JSON, js_name = stringify)]
    fn json_stringify(value: &JsValue, replacer: &JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = Reflect, js_name = set)]
    fn put(target: &JsValue, key: &str, value: &JsValue) -> bool;

    type Float32Array;
    #[wasm_bindgen(method, getter)]
    fn length(this: &Float32Array) -> u32;
    #[wasm_bindgen(method, js_name = set)]
    fn take(this: &Float32Array, from: &[f32]);
}

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export type TrackName = "genesis" | "clock" | "heartbeat";
export interface ClockData { human_period_h: number; mouse_period_h: [number, number]; segments: number }
/** What to play. Only the track is needed. */
export interface Request {
  track: TrackName | "1" | "2" | "3" | 1 | 2 | 3;
  /** From 1, which it is when it is left out. */
  version?: number;
  /** Another seed is another piece. Genesis takes none. */
  seed?: number;
  /** Other data than the measured ones, for the clock. */
  data?: ClockData;
}
export interface VersionAbout { number: number; name: string; about: string }
export interface Label { t: number; text: string }
export interface About {
  name: TrackName; number: number; title: string; when: string; about: string; before?: string; card: string;
  versions: VersionAbout[]; credit: string;
}
export interface Mark { t: number; short: string; text: string; value?: number; claim?: string }
export interface Movement { name: string; scene: string; start_s: number; end_s: number; reading: string }
export interface Summary {
  request: Request; slug: string; title: string; number: number; seconds: number; faster_than_life: number | null;
  before: string | null; words: string; movements: Movement[]; marks: Mark[]; labels: Label[]; moment: { from_s: number; to_s: number; why: string };
}
export interface DataNote { t: number; at: number; hz?: number; pan: number; values: Record<string, number> }
export interface Measured { integrated_lufs: number; peak_dbfs: number; true_peak_dbtp: number }
export interface Rendered { wav: Uint8Array; frames: number; sha256: string; measured: Measured | null }
export interface GenesisFiles { wav: Uint8Array; stem_wav: Uint8Array; manifest_json: string; record_json: string; score_csv: string }
"#;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Request | string")]
    pub type RequestJs;
    #[wasm_bindgen(typescript_type = "About[]")]
    pub type AboutJs;
    #[wasm_bindgen(typescript_type = "Summary")]
    pub type SummaryJs;
    #[wasm_bindgen(typescript_type = "DataNote[]")]
    pub type DataNotesJs;
    #[wasm_bindgen(typescript_type = "Rendered")]
    pub type RenderedJs;
    #[wasm_bindgen(typescript_type = "GenesisFiles")]
    pub type GenesisJs;
}

type Js<T> = Result<T, JsError>;

fn ok<T>(r: imp::Result<T>) -> Js<T> {
    r.map_err(|e| JsError::new(&e.to_string()))
}

/// The JSON text of a request; text is taken to be JSON already. JSON would write NaN as null and a function not at all, so
/// both are refused here.
fn json_of(value: &JsValue) -> Js<String> {
    if let Some(text) = value.as_string() {
        return Ok(text);
    }
    let odd = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&odd);
    let look =
        Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(move |key: JsValue, v: JsValue| {
            if v.is_function() || v.is_symbol() || v.as_f64().is_some_and(|x| !x.is_finite()) {
                seen.borrow_mut()
                    .get_or_insert(key.as_string().unwrap_or_default());
            }
            v
        });
    let text = json_stringify(value, look.as_ref())
        .ok()
        .and_then(|t| t.as_string());
    match (text, odd.take()) {
        (Some(text), None) => Ok(text),
        (_, Some(key)) if !key.is_empty() => Err(JsError::new(&format!(
            "the request: {key} must be a finite number, a text or a plain object"
        ))),
        _ => Err(JsError::new(
            "the request: it must be a plain object, such as { track: \"clock\" }, or its JSON text",
        )),
    }
}

fn piece_of(request: &RequestJs) -> Js<imp::Piece> {
    ok(imp::compose(&ok(imp::Request::from_json(&json_of(
        request,
    )?))?))
}

fn to_js(value: &impl Serialize) -> Js<JsValue> {
    Ok(json_parse(&serde_json::to_string(value)?))
}

/// A number. JavaScript would turn text, `null` and `true` into one.
fn number(name: &str, x: &JsValue) -> Js<f64> {
    x.as_f64()
        .ok_or_else(|| JsError::new(&format!("{name} must be a number")))
}

fn text(name: &str, x: &JsValue) -> Js<String> {
    x.as_string()
        .ok_or_else(|| JsError::new(&format!("{name} must be a text")))
}

/// The crate version.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// The tracks of the album: their titles, words and versions.
#[wasm_bindgen]
pub fn tracks() -> Js<AboutJs> {
    Ok(to_js(&imp::tracks())?.unchecked_into())
}

/// A track without its notes and its sound: its length, words, movements, the moments that have words, and in `labels` the count of
/// every moment.
#[wasm_bindgen]
pub fn compose(request: &RequestJs) -> Js<SummaryJs> {
    Ok(to_js(&piece_of(request)?.summary())?.unchecked_into())
}

/// The notes as a score@1; `null` for Genesis, whose notes are in its manifest.
#[wasm_bindgen(unchecked_return_type = "any")]
pub fn score(request: &RequestJs) -> Js<JsValue> {
    to_js(&piece_of(request)?.score())
}

/// The band as an ensemble@1 of functional-music-generators; `null` for Genesis.
#[wasm_bindgen(unchecked_return_type = "any")]
pub fn band(request: &RequestJs) -> Js<JsValue> {
    to_js(&piece_of(request)?.band())
}

/// Every note in the order of time, with its part, its pitch, and in `why` and `claim` where it comes from: a list of events
/// for visuals-core.
#[wasm_bindgen(unchecked_return_type = "any[]")]
pub fn events(request: &RequestJs) -> Js<JsValue> {
    to_js(&ok(piece_of(request)?.events())?)
}

/// The notes that carry data, by their layer: `segments` or `mouse` for the clock, `heart` for the heartbeat.
#[wasm_bindgen]
pub fn data_notes(
    request: &RequestJs,
    #[wasm_bindgen(unchecked_param_type = "string")] layer: &JsValue,
) -> Js<DataNotesJs> {
    let layer = text("layer", layer)?;
    Ok(to_js(&ok(piece_of(request)?.data_notes(&layer))?)?.unchecked_into())
}

/// The picture of every movement, as visuals-piece@1; second 0 of each is the beginning of its movement.
#[wasm_bindgen(unchecked_return_type = "any[]")]
pub fn pictures(request: &RequestJs) -> Js<JsValue> {
    to_js(&ok(piece_of(request)?.pictures())?)
}

/// The picture of a stretch in a scene of visuals-core, as a visuals-piece@1 whose second 0 is `from_s`. The scenes are `field`,
/// `rings`, `cells` and `pulse` for Genesis, `ladder`, `orbit` and `rain` for the clock, `field`, `pulse` and `rain` for the heartbeat.
#[wasm_bindgen(unchecked_return_type = "any")]
pub fn picture(
    request: &RequestJs,
    #[wasm_bindgen(unchecked_param_type = "number")] from_s: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] to_s: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] scene: &JsValue,
) -> Js<JsValue> {
    let (from_s, to_s, scene) = (
        number("from_s", from_s)?,
        number("to_s", to_s)?,
        text("scene", scene)?,
    );
    to_js(&ok(piece_of(request)?.picture(from_s, to_s, &scene))?)
}

/// The moments with words as a caption track (WebVTT).
#[wasm_bindgen]
pub fn captions(request: &RequestJs) -> Js<String> {
    Ok(piece_of(request)?.captions())
}

/// Where every sound comes from, as a sonification-manifest/0.2 without a file. That of Genesis comes with `genesis_files`.
#[wasm_bindgen(unchecked_return_type = "any")]
pub fn manifest(request: &RequestJs) -> Js<JsValue> {
    to_js(&ok(piece_of(request)?.manifest(None))?)
}

/// The notes as a standard MIDI file. For Genesis it takes as long as `genesis_files`.
#[wasm_bindgen]
pub fn midi(request: &RequestJs) -> Js<Vec<u8>> {
    ok(piece_of(request)?.midi())
}

/// The SHA-256 of the WAV file of a stretch: the same in Rust, Python and JavaScript.
#[wasm_bindgen]
pub fn fingerprint(
    request: &RequestJs,
    #[wasm_bindgen(unchecked_param_type = "number")] from_s: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] to_s: &JsValue,
) -> Js<String> {
    ok(piece_of(request)?.fingerprint(number("from_s", from_s)?, number("to_s", to_s)?))
}

/// A whole track as a 16-bit WAV file in memory, about 45 MB, with what it measures. To play it while it is made use `Stream`.
/// Genesis needs about 1.1 GB of memory for it.
#[wasm_bindgen]
pub fn render(request: &RequestJs) -> Js<RenderedJs> {
    let piece = piece_of(request)?;
    let mut wav = Vec::new();
    let rendered = ok(piece.render(&format!("{}.wav", piece.slug()), &mut wav, |_| {}))?;
    let out = to_js(
        &serde_json::json!({ "frames": rendered.frames, "sha256": rendered.sha256, "measured": rendered.measured }),
    )?;
    put(&out, "wav", &JsValue::from(wav));
    Ok(out.unchecked_into())
}

/// The five files of Genesis as they were released: it is rendered as a whole, in 20 to 60 seconds and about 1.1 GB of memory,
/// which a WebAssembly module does not give back. Do it in a worker of its own and end the worker.
#[wasm_bindgen]
pub fn genesis_files() -> Js<GenesisJs> {
    let files =
        ok(imp::compose(&imp::Request::new(imp::Track::Genesis))
            .and_then(|p| imp::genesis_files(&p)))?;
    let out = to_js(
        &serde_json::json!({ "manifest_json": files.manifest_json, "record_json": files.record_json, "score_csv": files.score_csv }),
    )?;
    put(&out, "wav", &JsValue::from(files.wav));
    put(&out, "stem_wav", &JsValue::from(files.stem_wav));
    Ok(out.unchecked_into())
}

/// The sound of track 2 or 3, made block by block while it plays. Call `free()` when it is no longer needed.
#[wasm_bindgen]
pub struct Stream(imp::Stream);

#[wasm_bindgen]
impl Stream {
    /// A stream from its first second. It throws for Genesis, which is rendered as a whole.
    #[wasm_bindgen(constructor)]
    pub fn new(request: &RequestJs) -> Js<Stream> {
        Ok(Self(ok(piece_of(request)?.stream())?))
    }

    /// Fills an array with the next frames, left and right in turn, and gives their number: less than half the array's length
    /// at the end, and then 0.
    pub fn fill(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Float32Array")] block: &JsValue,
    ) -> Js<u32> {
        let out: &Float32Array = block
            .dyn_ref()
            .ok_or_else(|| JsError::new("block must be a Float32Array"))?;
        let mut samples = vec![0.0f32; out.length() as usize / 2 * 2];
        let frames = self
            .0
            .fill(&mut samples)
            .map_err(|e| JsError::new(&e.to_string()))?;
        // `set` writes from the beginning; behind the end of the piece there is silence.
        out.take(&samples);
        Ok(frames as u32)
    }

    /// Goes on by so many frames without giving them, which takes as long as making them.
    pub fn skip(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "number")] frames: &JsValue,
    ) -> Js<()> {
        let x = number("frames", frames)?;
        if x.fract() != 0.0 || !(0.0..=9_007_199_254_740_991.0).contains(&x) {
            return Err(JsError::new(&format!(
                "frames must be a whole number from 0, got {x}"
            )));
        }
        self.0
            .skip(x as u64)
            .map_err(|e| JsError::new(&e.to_string()))
    }

    /// The frames of the whole track.
    #[wasm_bindgen(getter)]
    pub fn frames(&self) -> f64 {
        self.0.frames() as f64
    }

    /// The frames that were given or skipped.
    #[wasm_bindgen(getter)]
    pub fn position(&self) -> f64 {
        self.0.position() as f64
    }

    /// The frames a second.
    #[wasm_bindgen(getter)]
    pub fn sample_rate(&self) -> u32 {
        self.0.sample_rate()
    }
}
