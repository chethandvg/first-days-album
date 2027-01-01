// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The shared golden vectors and fingerprints, checked against the WebAssembly build, and what is JavaScript's own.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import { Worker } from "node:worker_threads";
import { checkDir } from "golden-vectors";

const PACKAGE = new URL("../pkg/node/first_days_album_wasm.js", import.meta.url);
const album = createRequire(import.meta.url)("../pkg/node/first_days_album_wasm.js");
const root = new URL("../../../", import.meta.url);

test("golden vectors", () => {
  assert.ok(checkDir(new URL("vectors/", root), album) > 0);
});

test("the sound is the same as in Rust", () => {
  const { sounds } = JSON.parse(readFileSync(new URL("tests/fixtures/fingerprints.json", root), "utf8"));
  assert.equal(sounds.length, 8);
  for (const { request, stretch_s, sha256 } of sounds) assert.equal(album.fingerprint(request, ...stretch_s), sha256, JSON.stringify(request));
});

test("Genesis is the released file, made in a worker that gives its memory back", async () => {
  const code = `const { parentPort } = require("node:worker_threads");
    const { wav, stem_wav, manifest_json } = require(${JSON.stringify(PACKAGE.pathname.replace(/^\/([A-Za-z]:)/, "$1"))}).genesis_files();
    parentPort.postMessage({ wav, stem_wav, manifest_json }, [wav.buffer, stem_wav.buffer]);`;
  const files = await new Promise((done, failed) => new Worker(code, { eval: true }).once("message", done).once("error", failed));
  const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
  assert.equal(sha(files.wav), "6431ca29fa6e81e1c0802a472ef399be2bcc0bd702ad34f3a712a69d8fb71958");
  assert.equal(sha(files.stem_wav), "217817a528726b0dd8a96696cec32ea207f25d6233a6f4803cea9fc506da7702");
  assert.equal(JSON.parse(files.manifest_json).audio.sha256, sha(files.stem_wav));
});

test("a track as data", () => {
  assert.deepEqual(album.tracks().map((t) => [t.number, t.name, t.versions.length]), [[1, "genesis", 1], [2, "clock", 3], [3, "heartbeat", 3]]);
  const request = { track: "heartbeat", version: 3 };
  const piece = album.compose(request);
  assert.deepEqual([piece.slug, piece.request, piece.movements.length], ["heartbeat-3", request, 4]);
  assert.deepEqual(album.compose(JSON.stringify(request)), piece);
  assert.equal(album.score(request).schema, "score@1");
  assert.equal(album.band(request).schema, "ensemble@1");
  assert.equal(album.manifest(request).schema, "sonification-manifest/0.2");
  assert.equal(album.pictures(request).length, 4);
  assert.ok(album.events(request).some((e) => e.why.startsWith("on a beat of the heart, 146 beats a minute")));
  assert.equal(piece.labels[1].text, "Week 6: 117 beats a minute");
  assert.ok(album.captions(request).startsWith("WEBVTT\n"));
  assert.equal(Buffer.from(album.midi(request).subarray(0, 4)).toString(), "MThd");
  assert.equal(album.score({ track: "genesis" }), null);
  const picture = album.picture({ track: "genesis" }, 157, 187, "cells");
  assert.equal(picture.events.find((e) => e.kind === "mark").value ?? 1, 1);
});

test("a stream gives the frames of the whole", () => {
  const stream = new album.Stream({ track: "clock", version: 3 });
  assert.deepEqual([stream.sample_rate, stream.position, stream.frames], [44100, 0, Math.round(album.compose({ track: "clock", version: 3 }).seconds * 44100)]);
  const block = new Float32Array(2 * 22050);
  assert.equal(stream.fill(block), 22050);
  assert.ok(block.some((v) => Math.abs(v) > 0.01));
  stream.skip(stream.frames - stream.position - 100);
  assert.equal(stream.fill(block), 100);
  assert.ok(block.subarray(200).every((v) => v === 0)); // behind the end there is silence
  assert.equal(stream.fill(block), 0);
  assert.throws(() => stream.fill([0, 0]), /Float32Array/);
  assert.throws(() => stream.skip("5"), /number/);
  assert.throws(() => stream.skip(0.5), /whole/);
  stream.free();
});

test("what cannot be played is an Error with a reason", () => {
  const wrong = [
    [undefined, /object/], [null, /object/], [7, /object/], [[], /object/], [{}, /track/], [{ track: "drums" }, /genesis/], [{ track: "clock", version: 9 }, /1 to 3/],
    [{ track: "clock", seed: NaN }, /seed/], [{ track: "clock", seed: 1.5 }, /whole/], [{ track: "clock", data: { human_period_h: Infinity } }, /human_period_h/],
    [{ track: "clock", version: "1" }, /version/], [{ track: "clock", colour: 1 }, /colour/], ["{", /request/],
  ];
  for (const [request, reason] of wrong) assert.throws(() => album.compose(request), reason, JSON.stringify(request));
  assert.throws(() => new album.Stream({ track: "genesis" }), /whole/);
  assert.throws(() => album.manifest({ track: "genesis" }), /Genesis/);
  assert.throws(() => album.picture({ track: "clock" }, 5, 5.2, "rain"), /stretch/);
  assert.throws(() => album.picture({ track: "clock" }, "5", 9, "rain"), /number/);
  for (const scene of ["nonsense", "", "cells"]) assert.throws(() => album.picture({ track: "clock" }, 0, 10, scene), /ladder, orbit, rain/);
});
