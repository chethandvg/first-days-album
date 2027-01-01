# First days album

**An album released track by track; each track ships its audio and its manifest, and the command draws its film.**

[![CI](https://github.com/chethandvg/first-days-album/actions/workflows/ci.yml/badge.svg)](https://github.com/chethandvg/first-days-album/actions/workflows/ci.yml)
[![Proofs](https://github.com/chethandvg/first-days-album/actions/workflows/proofs.yml/badge.svg)](https://github.com/chethandvg/first-days-album/actions/workflows/proofs.yml)
[![Licence](https://img.shields.io/badge/licence-PolyForm--Noncommercial--1.0.0-blue)](LICENSE)
[![crates.io](https://img.shields.io/crates/v/first-days-album)](https://crates.io/crates/first-days-album)
[![PyPI](https://img.shields.io/pypi/v/first-days-album)](https://pypi.org/project/first-days-album/)
[![npm](https://img.shields.io/npm/v/@chethandvg/first-days-album)](https://www.npmjs.com/package/@chethandvg/first-days-album)

> **Not released yet** (January 2027). The page, the music files and the packages named here do not exist online so far, and some of the libraries they need are not on crates.io or npm, so a clone alone does not build yet.

Music about the first weeks of life, composed by a program from numbers that people have measured: how fast cells divide, how a clock in cells counts out the spine, how fast a heart beats from week to week. Every note can say where it comes from.

**Listen now:** [the album in your browser](https://chethandvg.github.io/first-days-album/), which makes the sound on your device, or [FLAC and MP3 files in the newest release](https://github.com/chethandvg/first-days-album/releases/latest). Before you press Play: tracks 1 and 3 let you hear the heartbeat of human embryos, made by a computer; track 2 does not.

A museum can let the album run in a room, a teacher can ask a note why it is there, and anyone may use the music under CC BY 4.0.

Nothing here is a recording. The ticks of the clocks and the first cell divisions keep measured time; the heartbeats follow the measured median of each week, and what lies between two of them is an assumption; in Genesis the waking egg follows a model, and some times are assumptions. The chords, the tunes and the drums around them are composed, and that anything sounds, and how, is a choice. No effect of the music on anybody is claimed.

Part of **[Frequencies of Life](https://chethandvg.github.io/frequencies-of-life/)**, open code for the rhythms of life in which every claim says how it is known: proved, verified, tested, referenced or assumed.

## The tracks

| | Track | What it is | Its page |
|---|---|---|---|
| 1 | **Genesis** | From fertilisation to week 10 of gestation in five minutes: sperm tails, the waking egg of a model, the first divisions, a heart. The piece as it was released in December 2026, to the byte | [minute by minute](docs/tracks/1.md) |
| 2 | **Thirty-nine** | The segmentation clock counts out the 39 segments from which the spine is made, from the head down; from the neck to the sacrum the faster clock of the mouse runs beside it, and now and then the two meet | [minute by minute](docs/tracks/2.md) |
| 3 | **First heartbeat** | A slow piece through which a faster heart runs: the median rates of weeks 6 to 10 of gestation, beat by beat in real time | [minute by minute](docs/tracks/3.md) |

Tracks 2 and 3 have three versions each. The author chose the first of each by ear for the album, ambient and calm, and it plays when nothing is said; the other two are there to try.

**Before you listen:** track 3, and track 1 from 3:53 on, are about the heartbeat of human embryos. If you would rather not hear that today, track 2 has none. Track 1 has one sudden loud place, at 0:36.

![Stills of the pictures of the three tracks](docs/pictures.jpg)

*The pictures are drawn by [visuals-core](https://github.com/chethandvg/visuals-core) from the notes. They are signs and no images: cells are discs of light, and nobody is shown.*

## A first result

The quickest one is [the page](https://chethandvg.github.io/first-days-album/): press Play. To make the files yourself you need [Rust](https://rustup.rs); the first command compiles the program, which takes some minutes.

```bash
cargo install first-days-album
first-days render clock --version 2 --out the-clock
first-days check the-clock
```

`render` writes 245 seconds of music in about ten seconds, and beside it the manifest (where every sound comes from), the score, the band, a MIDI file, captions and a record with the hash of every file. `check` makes everything again and compares each byte.

The files of a release are checked in the same way, after the WAV file has been taken out of the FLAC (`HOW-TO-CHECK.txt` in the release says it too). Here for `clock-3`, with all its files in one folder and with the version of the command that the record names:

```bash
ffmpeg -i clock-3.flac -map_metadata -1 -fflags +bitexact -flags:a +bitexact clock-3.wav
first-days check .
```

## Use

### The page

The page plays the album in a browser and makes the sound on the listener's device, without audio files. Press the picture and it says which notes sound and where they come from. It works without a network once it has been opened, and it also runs as an installation: `?mode=installation&from=9&to=18`. It is at <https://chethandvg.github.io/first-days-album/>. How to build it is in [web](web), how to set it up in a room in [docs/installation.md](docs/installation.md).

### The command

```bash
first-days list                                        # the tracks and their versions
first-days render genesis --out genesis                # track 1; needs about 0.7 GB of memory
first-days render heartbeat --version 3 --seed 5 --out another   # another seed is another piece
first-days film clock --out clock.mp4                  # the film, 1920x1080; --size 1080x1920 for a phone
first-days short heartbeat --out short.mp4             # an upright clip of 42 seconds
first-days short clock --from 80 --to 120 --out mine.mp4
```

Beside every film its captions are written into a `.vtt` file. `film` and `short` need [visuals-core](https://github.com/chethandvg/visuals-core) (`npm install -g @chethandvg/visuals-core @napi-rs/canvas`) and ffmpeg.

The music is made from the numbers. If somebody measures a slower clock tomorrow, other numbers are other music:

```bash
echo '{"human_period_h": 5.5, "mouse_period_h": [2, 3], "segments": 38}' > slower.json
first-days render clock --data slower.json --out slower-clock
```

Numbers of your own are not called measured: with them no note and no picture names a claim or a paper.

### Rust

```rust
use first_days_album::{Request, Track, compose};

let piece = compose(&Request { version: 3, ..Request::new(Track::Heartbeat) })?;
let first = &piece.data_notes("heart")?[0];
assert_eq!(first.values["rate"], 117.0); // the median of week 6, in beats a minute

let mut stream = piece.stream()?; // the sound, made while it plays
let mut block = [0.0f32; 2 * 1024]; // left, right, left, right ...
stream.fill(&mut block)?;
println!("{}", piece.in_words());
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Python

```bash
pip install first-days-album
```

```python
import first_days_album as album

request = {"track": "clock", "version": 1}
for note in album.data_notes(request, "segments")[:3]:
    print(f"{note['t']:.2f} s: segment {note['values']['segment']:.0f}, {note['hz']:.1f} Hz")

stream = album.Stream(request)
second = stream.read(stream.sample_rate)  # a numpy array with one row a frame
print(second.shape, album.manifest(request)["schema"])
```

More is in [bindings/python](bindings/python).

### JavaScript

```bash
npm install @chethandvg/first-days-album
```

```js
const album = require("@chethandvg/first-days-album");

const request = { track: "heartbeat", version: 2 };
console.log(album.compose(request).marks.map((mark) => mark.short));

const stream = new album.Stream(request);
const block = new Float32Array(2 * 4096); // left, right, left, right ...
stream.fill(block); // hand it to an AudioWorklet
stream.free();
```

More is in [bindings/wasm](bindings/wasm).

## Claims and evidence

<!-- claims-table:start -->
| Claim | Level | Statement | Evidence |
|---|---|---|---|
| `album:CLOCKS-MEET` | P | Of two clocks that begin together, one with a tick every a units and one every b units (whole numbers, a above 0), tick number k of the first falls on a tick of the second exactly when b divided by the greatest common divisor of a and b divides k. | [`FirstDaysAlbum.clocks_meet`](proofs/FirstDaysAlbum/Basic.lean) |
| `album:HUMAN-AND-MOUSE-MEET` | P | A clock of 5 hours meets one of 3 hours at every third of its ticks, one of 2 hours at every second, and one of 2½ hours at each, if they begin together (counted in half hours: 10 against 6, 4 and 5). | [`FirstDaysAlbum.human_and_mouse`](proofs/FirstDaysAlbum/Basic.lean) |
| `album:TICK-TIME` | P | If a tick is n beats and the tempo is 60 · n · factor / (3600 · period) beats a minute, a tick lasts exactly the period of so many hours divided by the factor. | [`FirstDaysAlbum.tick_keeps_its_time`](proofs/FirstDaysAlbum/Basic.lean) |
| `album:HEARTBEAT-TIME` | P | Whatever number r of heartbeats goes to a beat of the music, if the tempo is the heart's rate divided by r, one heartbeat lasts 60 seconds divided by the heart's rate. | [`FirstDaysAlbum.heartbeat_keeps_its_time`](proofs/FirstDaysAlbum/Basic.lean) |
| `album:SEGMENT-COUNT` | R | At most 38 or 39 pairs of somites were seen in human embryos of the stages 14 to 16, and not 42 to 44, as is often written; the first four of them belong to the back of the head and the next eight to the neck. | O'Rahilly and Müller 2003, 'Somites, spinal ganglia, and centra', Cells Tissues Organs 173(2):75-92 ([doi:10.1159/000068948](https://doi.org/10.1159/000068948), [PMID 12649586](https://pubmed.ncbi.nlm.nih.gov/12649586/)); Müller and O'Rahilly 1986, 'Somitic-vertebral correlation and vertebral levels in the human embryo', American Journal of Anatomy 177(1):3-19 ([doi:10.1002/aja.1001770103](https://doi.org/10.1002/aja.1001770103), [PMID 3535481](https://pubmed.ncbi.nlm.nih.gov/3535481/)) |
| `album:GENESIS-RELEASED` | T | Track 1 is the released piece: the sound, the sound of its notes alone and its list of notes have the SHA-256 of the files that fertilization-sonification v0.1.0 released, in Rust, and in WebAssembly the first two. | [`tests/album.rs`](tests/album.rs), [`bindings/wasm/tests/vectors.test.mjs`](bindings/wasm/tests/vectors.test.mjs) |
| `album:SAME-SOUND` | T | The same request gives the same 16-bit samples in Rust, Python and WebAssembly: the SHA-256 of eight stretches of the six versions is the same in all three. A whole track that is composed and rendered again gives the same files, byte for byte. | [`tests/sound.rs`](tests/sound.rs), [`tests/command.rs`](tests/command.rs), [`bindings/python/tests/test_vectors.py`](bindings/python/tests/test_vectors.py), [`bindings/wasm/tests/vectors.test.mjs`](bindings/wasm/tests/vectors.test.mjs) |
| `album:DATA-ON-TIME` | T | Every note that carries data stands where an independent program puts it from the measured numbers and the stated mapping: all 39 segments and all ticks of the mouse's clock in the three versions of track 2, and every heartbeat in the three versions of track 3, within 0.000005 seconds, its pitch within 0.000005 Hz; the manifest says the same times. Where a player of the band is a little early or late on purpose, it is one that carries no data. | [`vectors/clocks.json`](vectors/clocks.json), [`vectors/heart.json`](vectors/heart.json), [`tests/album.rs`](tests/album.rs) |
| `album:HEART-GOES-ON` | T | In every version of track 3 the heart does not pause once it has begun, from beat to beat it lasts 60 seconds divided by its rate, and its last beat comes less than 0.36 seconds before the last note of the piece ends, while the whole music fades over 12 seconds or more. | [`tests/album.rs`](tests/album.rs) |
| `album:DATA-MOVES-MUSIC` | T | Another period of the human or of the mouse's clock, or another number of segments, gives another score and another sound of track 2, compared in two seconds of the neck; so does another seed, for both tracks. Every seed from 0 to 39 and the largest one give a score without a fault and a MIDI file. With numbers of one's own no note, mark, source or picture names a claim or a paper. | [`tests/album.rs`](tests/album.rs) |
| `album:LOUDNESS` | T | Each of the six versions, played from beginning to end, has an integrated loudness of -20 LUFS within 0.1 LU and a true peak of at most -1 dBTP. It is heard from its first second on, has no second below -45 dB before its last fade, and its loudest movement comes after a softer beginning and before a softer end. Its momentary loudness (400 ms) is never more than 8 LU above the integrated one, and rises by less than 20 LU within half a second to any place 5 LU above it. In Genesis it rises by more than 40 LU within half a second at 0:36, to 12 LU above the integrated loudness of the piece. | [`tests/sound.rs`](tests/sound.rs) |
| `album:MANIFEST` | T | The manifest of every version passes the validator of sonification-manifest 0.2 without a warning. Every part of the score is a layer, and each layer is either made from data, with the claim of each source and the mapping, or composed, with the program, its version and its seed. A layer names exactly the sources that the claims of its notes stand for; that of the bells for the segments also names the count of the segments, which is what they ring. With numbers of one's own for the clock the manifest is valid too, and the validator's one warning is that nobody knows where the three numbers come from (three sets of numbers). | [`tests/album.rs`](tests/album.rs), [`bindings/python/tests/test_vectors.py`](bindings/python/tests/test_vectors.py) |
| `album:CHECK-FINDS-CHANGES` | T | check passes the folder that render wrote, and fails when one bit of the sound, the end of the manifest or one letter of the captions has changed, a file is missing, or the record names another hash, another seed or a file outside of the folder. | [`tests/command.rs`](tests/command.rs), [`bindings/python/tests/test_vectors.py`](bindings/python/tests/test_vectors.py) |
| `album:NO-PROMISES` | T | No text of the tracks, the documents, the READMEs and the page has one of nine words of a health promise or of a call to play the music to a baby. The manifests of tracks 2 and 3 say that nothing here is a recording and that no effect is claimed. | [`tests/album.rs`](tests/album.rs) |
| `album:INPUT-VALIDATION` | T | An unknown track, version, field or layer, a scene in which the track cannot be drawn, a number that is NaN, infinite, out of its range or not whole where it counts something, and a stretch outside of the piece are errors that name what is wrong: an AlbumError in Rust, exit status 2 of the command, a ValueError or TypeError in Python, an Error in JavaScript, and never a panic. | [`tests/album.rs`](tests/album.rs), [`tests/command.rs`](tests/command.rs), [`vectors/clocks.json`](vectors/clocks.json), [`bindings/python/tests/test_vectors.py`](bindings/python/tests/test_vectors.py), [`bindings/wasm/tests/vectors.test.mjs`](bindings/wasm/tests/vectors.test.mjs) |
| `album:PAGE-PLAYER` | T | What the page hands to the loudspeaker is the track, from its beginning or any other place, out of eight buffers of half a second that go round, also over a new way to the audio thread after the first one was lost while it was full. A loop of a thousand tracks out of five needs no more buffers, tapes or open generators than one round does, and Genesis is asked for once in a loop of five tracks. | [`web/test/queue.test.mjs`](web/test/queue.test.mjs), [`web/test/player.test.mjs`](web/test/player.test.mjs), [`web/test/worker.test.mjs`](web/test/worker.test.mjs) |
| `album:INSTALLATION-LOOP` | T | Against a clock that runs through thirty days, the installation plays its list in order, is silent and dark outside of its hours, also over midnight, and its whole state is no larger at the end than after its first round. After a sleep the track begins again; where the sound is lost the picture goes on and the sound is taken up at its place; without a press of Start no sound is asked for. The title of a track with a heartbeat says so and stands for 16 seconds. | [`web/test/show.test.mjs`](web/test/show.test.mjs), [`web/test/worker.test.mjs`](web/test/worker.test.mjs), [`web/test/page.test.mjs`](web/test/page.test.mjs) |
| `album:NOTE-SAYS-WHY` | T | Asked at any moment of any version, one every 3.7 seconds, the page names notes that sound then, or the last one before; each with a plain name and a sentence, and with the claim behind it where it carries data. No formula, Roman numeral or name of a drum stands in what is said of a note that carries data. | [`web/test/notes.test.mjs`](web/test/notes.test.mjs) |
| `album:NUMBER-OF-THE-MOMENT` | T | The rate that the large letters of track 3 show is within 3 beats a minute of the beat that sounds, or they give the way from one rate to another and the beat lies on it, at every beat of the three versions; in track 2 every segment is counted in them at its own tick. | [`tests/album.rs`](tests/album.rs) |
| `album:FLASHES` | T | The pictures of all movements of Genesis and of the six versions pass the flash check of visuals-core from beginning to end at 1920 by 1080: at most three flashes in any second, which WCAG 2.3.1 allows. | [`web/test/pictures.mjs`](web/test/pictures.mjs) |
| `album:CLOCK-MAPPING` | M | In track 2 one tick of the human clock is eight beats of the music, and the tempo follows from the measured period and a factor of 2700, 3000 or 4000. Each segment is one bell note: a step higher on a scale of five steps than the one before, from the home note again in every region, and from left to right between head and tail. Under it as many strokes as the region has segments so far are spread over the tick, as evenly as they can be; in version 3 they are played twice in every tick, each time within half of it. | assumption: A mapping, not a finding: chosen so that the climb can be heard and the ratio of the two periods stays what it is. |
| `album:ONE-TICK-ONE-SEGMENT` | M | Every segment takes one tick, and every tick has the period that was measured in cells in a dish. The regions have 4, 8, 12, 5, 5 and the rest of the segments: 4 for the back of the head and 8 for the neck as Müller and O'Rahilly count them, and 12, 5 and 5 as many as there are bones in the chest, the loins and the sacrum of a grown spine. | assumption: In an embryo the pace may change on the way. The period of 5 hours is a round figure; another study gives 5 to 6. |
| `album:MOUSE-BESIDE-HUMAN` | M | The clock of the mouse is heard from the neck to the sacrum and goes through its measured range: 3 hours in the neck, 2 in the chest, 2½ in the loins and the sacrum. It enters at the neck together with a tick of the human clock and is started anew with one at the chest and at the loins, so its last stroke in the neck is followed by the next one after one hour. | assumption: The two never run in one body. Which period is heard where was chosen by the ratio: far apart, close, and one that always meets. That they meet at every third, every second and every tick follows from the round figures and is no finding. |
| `album:HEART-MAPPING` | M | In track 3 each heartbeat is a soft low sound at its real time, with a second, softer one at three eighths of the beat. The age runs evenly from beat to beat in version 1; in versions 2 and 3 each week keeps its median, and in version 2 the last two bars of a week lead to the next. | assumption: The rates are those of biological-rhythms-dataset (bio:HUMAN-EHR-6W to bio:HUMAN-EHR-10W, and bio:HEART-RATE-AT between them). The place of the second sound was not measured. |
| `album:PICTURES` | M | Every movement has a scene of visuals-core. In tracks 2 and 3 the segments, the pattern and the heart are seen when they are heard, in every movement; the mouse's clock in the scene orbit; the tune and the bass in the scene rain, and what plays with the heart in the scenes rain and pulse; the chords before the heart begins in the scene field. The other notes, among them the later chords, the bells and the drums, are heard and not drawn. In the scene ladder a segment that was counted stays lit until its region is complete. Which scene, and its colours, is a choice. The pictures are signs and no images: cells are discs of light, the heart is a form that opens, and nobody is shown. | assumption: That a note is seen as it is heard, higher notes farther or higher up, is a way to read the music and not a finding. |
<!-- claims-table:end -->

Levels: **P** machine-checked proof (Lean 4) · **V** verified numerics · **T** tested · **R** referenced (DOI or PMID) · **M** model assumption.

The measured rates and periods are claims of [biological-rhythms-dataset](https://github.com/chethandvg/biological-rhythms-dataset#claims-and-evidence) (`bio:`), what Genesis is made of is explained by [fertilization-sonification](https://github.com/chethandvg/fertilization-sonification#claims-and-evidence) (`genesis:`), and that a common factor keeps the ratio of two frequencies is proved in [rhythm-units](https://github.com/chethandvg/rhythm-units#claims-and-evidence) (`rhythm:SCALE-RATIO-INVARIANT`).

## Limits

- **Whether it is good music is for ears to say.** The tests find holes, wrong times and loud places. They cannot tell whether a tune is worth remembering.
- **The clock was measured in cells in a dish** and has not been recorded in an embryo. That every segment takes one tick of the same length is an assumption (`album:ONE-TICK-ONE-SEGMENT`).
- **The heart rates are medians** from pregnancies after IVF that ended with a birth. They say nothing about a single one.
- **No whole film has been made yet.** The command draws the film of every track, short samples of all scenes have been looked at, and the release holds no video. The page draws the same pictures while it plays.
- **The two clocks meet as they do because the figures are round.** The study that gives 2 to 3 hours for the mouse gives 5 to 6 for human cells; the album takes the 5 of the other studies. With 5½ the clocks would meet more seldom ([track 2](docs/tracks/2.md)).
- **Genesis is rendered as a whole.** It needs about 0.7 GB of memory in the command and in Python and about 1.1 GB in WebAssembly, so in the browser and in Node, and it has no `Stream`. A phone may not have that; the page then says so, and the other tracks play.
- **Speed.** On one core of an AMD Ryzen 7 6800H, in WebAssembly under Node: Genesis 19 seconds; tracks 2 and 3 between 3 and 7 seconds a version, the first second of music after about 0.1 seconds, with 28 to 49 MB in the module and up to 48 MB for a finished track. `node web/measure.mjs` measures it on your computer. No phone has been measured.
- **Not heard in Safari yet.** The page and the installation were run in Chromium and Firefox with sound, on one Windows computer, and in WebKit without it, for Playwright's WebKit for Windows has no Web Audio ([`web/test/browser`](web/test/browser)). No telephone and no iPhone has played them.
- **Music for a room.** The versions of tracks 2 and 3 are equally loud, -20 LUFS, and made for loudspeakers and headphones at a moderate level. Genesis has one sudden loud place, at 0:36 ([how loud in a room](docs/installation.md#how-loud)). Never put headphones or a loudspeaker on a pregnant belly.

## How it is verified

- **Proofs:** the Lean 4 files in [`proofs/`](proofs) prove the P-level claims: when the two clocks meet, and that a tempo which follows the data leaves the data's own time as it is. CI rebuilds them with Mathlib, rejects `sorry`, and allows only the standard axioms (`propext`, `Classical.choice`, `Quot.sound`).
- **Implementation:** one Rust implementation, compiled to Python (PyO3) and WebAssembly. The golden vectors in [`vectors/`](vectors), worked out by an independent program from the measured numbers, hold every note that carries data, and eight fingerprints of the sound are the same in all three: Rust and Python on Linux and Windows, WebAssembly on Linux.
- **The sound itself:** every version is played from beginning to end; its loudness, its true peak, holes, its climb and its end are measured ([`tests/sound.rs`](tests/sound.rs)).
- **The page's way of the sound**, the player and the installation against a clock that runs through thirty days ([`web/test`](web/test)) are tested in Node together with the WebAssembly bindings, also in CI.
- **By hand, not in CI:** the flash check of all pictures (`npm run test:pictures` in `web/`), and `npm test` there, which also presses every key of the page against a stand-in for the browser and checks its finished folder. The workflow that publishes the page runs the second.
- **What the proofs don't cover:** they are about exact numbers. The Rust code uses 64-bit and 32-bit floating point, so its rounding is checked by the tests, not by the proofs. Nothing is proved about how the music sounds.

## Cite

If you use this work, please cite it. GitHub's **Cite this repository** button gives APA and BibTeX from [CITATION.cff](CITATION.cff). For the music alone, the line at the end of each track's page is enough.

## Licence

Code: free for non-commercial use under the PolyForm Noncommercial License 1.0.0 ([LICENSE](LICENSE)). For commercial use, see [COMMERCIAL.md](COMMERCIAL.md). Music, audio, video, pictures, scores and manifests: CC BY 4.0 ([LICENSES/CC-BY-4.0.txt](LICENSES/CC-BY-4.0.txt)), also for money. Copyright notices are in [NOTICE](NOTICE).
