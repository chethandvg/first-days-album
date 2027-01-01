// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// "Where does this note come from?", the QR code, and the rendering of Genesis that is timed first.

import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";
import { TIMES, estimate } from "../genesis.js";
import { LONGEST_S, clock, firstAt, ledgerOf, noteName, notesAt, tell, wordsAt } from "../notes.js";
import { LONGEST, correction, qr, qrPath } from "../qr.js";
import { addressFor } from "../show.js";

const album = createRequire(import.meta.url)("../../bindings/wasm/pkg/node/first_days_album_wasm.js");

test("at every moment of every track the notes that are told are those that sound then, and each says why", () => {
  for (const { name, versions } of album.tracks()) {
    for (const { number: version } of versions) {
      const events = album.events({ track: name, version });
      const { seconds, marks } = album.compose({ track: name, version });
      // Genesis brings its manifest with its sound; the page tells its notes without.
      const layers = new Map(name === "genesis" ? [] : album.manifest({ track: name, version }).layers.map((l) => [l.id, l]));
      let some = 0;
      for (let t = 1; t < seconds - 4; t += 3.7) {
        const notes = notesAt(events, t);
        const sounds = (e) => t - e.t < 0.7 + (e.dur ?? 0);
        some += notes.some(sounds);
        assert.ok(notes.length && notes.length <= 6);
        // Where nothing sounds it is the last note before, and only that one.
        assert.ok(notes.every(sounds) || (notes.length === 1 && events[firstAt(events, t + 0.06) - 1] === notes[0]));
        for (const e of notes) {
          assert.ok(e.t <= t + 0.06);
          assert.ok(!e.claim || ledgerOf(e.claim), e.claim);
          const { title, text, reason } = tell(e, layers.get(e.part));
          assert.ok(layers.has(e.part) || name === "genesis", `${name}-${version}: no layer ${e.part}`);
          assert.match(text, /^[A-Z0-9].{3,}\.$/);
          // Whoever reads this may never have read music: no drum of the player, no formula, no Roman number.
          assert.doesNotMatch(title, /\b(kick|snare|rim|hat|tom|ride|crash|shaker|clap|deep|light|answer|memory|sweep)\b/i);
          assert.doesNotMatch(text, /E\(|\b[IViv]+\b|\b(kick|snare|rim|hat|hats|tom)\b/, `${name}-${version} at ${t}`);
          if (e.claim) assert.equal(reason, "");
          else if (name !== "genesis") assert.match(text, /carries no number/);
        }
      }
      assert.ok(some > 0.75 * ((seconds - 5) / 3.7), `${name}-${version}: ${some} of ${(seconds - 5) / 3.7}`);
      assert.ok(events.every((e, i) => (e.dur ?? 0) < LONGEST_S && (!i || e.t >= events[i - 1].t)));
      assert.ok(marks.length > 5);
    }
  }
});

test("a tick of the human clock is told first, and the side of the picture chooses the pitch", () => {
  const events = album.events({ track: "clock" });
  const tick = album.data_notes({ track: "clock" }, "segments")[8];
  const notes = notesAt(events, tick.t + 0.1);
  assert.ok(notes[0].claim);
  const pitches = (side) => notesAt(events, tick.t + 0.1, { side, most: 99 }).filter((e) => e.hz).map((e) => e.hz);
  assert.equal(pitches(1)[0], Math.max(...pitches(1)));
  assert.equal(pitches(0)[0], Math.min(...pitches(0)));
  assert.deepEqual(notesAt([], 5), []);
  assert.equal(firstAt([{ t: 1 }, { t: 2 }, { t: 2 }, { t: 3 }], 2), 1);
});

test("a note is told in plain words, and the composer's own reason stands apart", () => {
  const clockLayers = new Map(album.manifest({ track: "clock" }).layers.map((l) => [l.id, l]));
  const heartLayers = new Map(album.manifest({ track: "heartbeat" }).layers.map((l) => [l.id, l]));
  const first = (request, part) => album.events(request).find((e) => e.part === part);
  const pattern = tell(album.events({ track: "clock" }).filter((e) => e.part === "pattern")[5], clockLayers.get("pattern"));
  assert.match(pattern.title, /^[A-G].* Hz · the count so far$/);
  assert.match(pattern.text, /^Stroke \d of \d, one for each segment of the back of the head so far\.$/);
  const beat = tell(first({ track: "heartbeat" }, "heart"), heartLayers.get("heart"));
  assert.deepEqual(beat, { title: "The heartbeat", text: "117 beats a minute at 6.50 weeks of gestation.", reason: "" });
  assert.match(tell(first({ track: "heartbeat" }, "harp"), heartLayers.get("harp")).text, /^On a beat of the heart, 1\d\d(\.\d)? beats a minute; the note is one of the chord\.$/);
  const chord = tell(first({ track: "clock" }, "glass"), clockLayers.get("glass"));
  assert.match(chord.text, /^The chords, held or struck\. This one was composed by a program and carries no number\.$/);
  const waking = [...new Set(album.events({ track: "genesis" }).map((e) => e.why).filter((why) => why.startsWith("in a model of the egg: ")))];
  assert.equal(waking.length, 5);
  assert.ok(waking.every((why) => !/exocytosis|meiosis|mRNA|pronuclei/i.test(why)), waking.join());
  const titles = new Set(album.events({ track: "genesis" }).map((e) => tell(e).title.replace(/^.* · /, "")));
  console.log(`Genesis: ${[...titles].join("; ")}`);
  for (const title of titles) assert.doesNotMatch(title, /exocytosis|zona|meiosis|anaphase|polar body|mRNA|pronuclei|oscillation/i);
  assert.ok(album.events({ track: "genesis" }).filter((e) => /^\d+ cells/.test(e.why)).every((e) => e.why.endsWith("assumed time") === e.value > 8));
  assert.match(chord.reason, /^(Root|Third|Fifth) of [IV]+, .* of the tonic/);
});

test("the large letters count, and the sentence stays with the mark", () => {
  const piece = album.compose({ track: "clock" });
  assert.deepEqual([wordsAt(piece, 107).label, wordsAt(piece, 81).label], ["Segment 17 of 39", "Segments 13 to 24: the chest"]);
  assert.match(wordsAt(piece, 107).mark.text, /the chest/);
  assert.equal(wordsAt(album.compose({ track: "heartbeat" }), 78).label, "Week 7: 141 beats a minute");
});

test("every scene that a track can be drawn in is one of visuals-core, and draws all of it", () => {
  const known = ["cells", "field", "ladder", "orbit", "pulse", "rain", "rings", "strings"];
  const drawn = new Set();
  for (const { name } of album.tracks()) {
    const { seconds } = album.compose({ track: name });
    for (const scene of known) {
      let picture;
      try {
        picture = album.picture({ track: name }, 0, seconds, scene);
      } catch (error) {
        assert.match(error.message, /^the scene must be /);
        continue;
      }
      assert.equal(picture.scene, scene);
      drawn.add(`${name} ${scene}`);
    }
  }
  assert.equal(drawn.size, 4 + 3 + 3);
});

test("names of notes, times, and the words of a moment", () => {
  assert.deepEqual([440, 261.63, 27.5, 466.2, 8.18].map(noteName), ["A4", "C4", "A0", "B flat4", "C-1"]);
  assert.deepEqual([0, 59.9, 60, 605].map(clock), ["0:00", "0:59", "1:00", "10:05"]);
  const piece = album.compose({ track: "clock" });
  assert.equal(wordsAt(piece, 0).index, 0);
  assert.equal(wordsAt(piece, 9999).index, piece.movements.length - 1);
  assert.match(wordsAt(piece, 26.7).mark.text, /neck/);
});

test("Genesis is said to take as many times longer as was measured", () => {
  let now = 0;
  const module = { fingerprint: (request, from, to) => ((now += 1000), assert.deepEqual([request, from, to], [{ track: "clock" }, 0, 10])) };
  assert.equal(estimate(module, () => now), TIMES);
});

test("the address for visitors is never one of this computer only", () => {
  assert.equal(addressFor(null, new URL("https://example.org/album/?mode=installation")), "https://example.org/album/");
  assert.equal(addressFor(null, new URL("http://localhost:8851/")), null);
  assert.equal(addressFor(null, new URL("http://127.0.0.1/")), null);
  assert.equal(addressFor("https://example.org/a", new URL("http://localhost:8851/")), "https://example.org/a");
  assert.equal(addressFor("none", new URL("https://example.org/")), null);
});

// The correction bytes of "HELLO WORLD" at level M are the well-known example of the format.
test("a QR code: its correction bytes, its fixed parts and its limit", () => {
  const data = [32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17];
  assert.deepEqual(correction(data, 10), [196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
  for (const [length, size] of [[1, 21], [14, 21], [15, 25], [26, 25], [27, 29], [42, 29], [43, 33], [62, 33], [63, 37], [84, 37], [85, 41], [LONGEST, 41]]) {
    const grid = qr("x".repeat(length));
    assert.equal(grid.length, size, `${length} bytes`);
    const finder = (r, c) => Array.from({ length: 7 }, (_, y) => Array.from({ length: 7 }, (_, x) => (grid[r + y][c + x] ? "#" : ".")).join("")).join(" ");
    const wanted = "####### #.....# #.###.# #.###.# #.###.# #.....# #######";
    for (const [r, c] of [[0, 0], [0, size - 7], [size - 7, 0]]) assert.equal(finder(r, c), wanted);
    // Both copies of the format say the same, and it is a true word of its code: level M and the mask.
    const first = [0, 1, 2, 3, 4, 5, 7, 8].map((r) => grid[r][8]);
    assert.deepEqual(first, Array.from({ length: 8 }, (_, i) => grid[8][size - 1 - i]));
  }
  assert.throws(() => qr("x".repeat(LONGEST + 1)), /106 bytes, the text has 107/);
  assert.throws(() => qr("é".repeat(60)), /120/);
  const { path, size } = qrPath("https://example.org/");
  assert.equal(size, 25 + 8);
  assert.match(path, /^M4 4h1v1h-1z/);
});
