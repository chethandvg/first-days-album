// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The way of the sound from the generator to the loudspeaker, with the real WebAssembly module and no browser.

import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { before, test } from "node:test";
import { BUFFERS, Queue, Tape } from "../queue.js";
import { RATE, Shelf, TAPES, TRIM_DB, keyOf } from "../shelf.js";

const album = createRequire(import.meta.url)("../../bindings/wasm/pkg/node/first_days_album_wasm.js");

/** A shelf and a queue whose messages wait in two lists until `deliver` takes them, as between two threads. `open` puts a new queue
 *  in the place of the old one, as worker.js does it when the audio graph is new. */
function line(module = album) {
  const [told, steps] = [[], []];
  const shelf = new Shelf(module, { tell: (message) => told.push(message), later: (step) => steps.push(step) });
  const open = () => {
    const [toQueue, toFeeder, buffers] = [[], [], new Set()];
    const queue = new Queue((buffer) => toFeeder.push(buffer));
    const feeder = shelf.connect((message, [buffer]) => {
      assert.equal(message.buffer, buffer);
      buffers.add(buffer);
      toQueue.push(message);
    });
    const deliver = () => {
      while (toFeeder.length) feeder.back(toFeeder.shift());
      while (toQueue.length) queue.push(toQueue.shift());
    };
    return Object.assign(way, { queue, buffers, deliver });
  };
  /** Makes everything that is to be made. */
  const make = () => {
    while (steps.length) steps.shift()();
  };
  const way = { shelf, told, steps, make, open };
  return open();
}

/** Plays so many frames, or until the end, in blocks of 128, and gives the sound. */
function listen({ queue, deliver }, most = Infinity) {
  const heard = [];
  const [left, right] = [new Float32Array(128), new Float32Array(128)];
  while (!queue.ended && heard.length < 2 * most) {
    deliver();
    const from = queue.played;
    queue.play(left, right);
    if (queue.played === from) break;
    for (let i = 0; i < queue.played - from; i += 1) heard.push(left[i], right[i]);
  }
  return heard;
}

/** Ten seconds of a track, as the page has to give them: 16-bit samples, `trim` dB softer. */
let whole;
const clock = { track: "clock", version: 3 };
const TEN = 10 * RATE;
const gain = 10 ** (TRIM_DB.clock / 20);
before(() => {
  const stream = new album.Stream(clock);
  whole = new Float32Array(2 * TEN);
  stream.fill(whole);
  stream.free();
});
const same = (heard, from) => {
  assert.ok(heard.length > 0);
  for (let i = 0; i < heard.length; i += 1) assert.ok(Math.abs(heard[i] - gain * whole[2 * from + i]) < 2 / 32_768, `sample ${i}`);
};

test("what is played is the track, from the beginning and from any place, out of a set number of buffers", () => {
  const way = line();
  way.shelf.told({ id: 1, play: clock });
  assert.equal(way.queue.waiting.length, 0); // nothing is there yet
  for (let i = 0; i < 12; i += 1) way.steps.shift()();
  way.deliver();
  way.queue.begin(1);
  same(listen(way, 6 * RATE), 0);
  // Another place of the same track is there at once.
  way.shelf.told({ id: 2, play: clock, at: 1.5 });
  way.queue.begin(2);
  same(listen(way, 4 * RATE), 1.5 * RATE);
  assert.equal(way.queue.missed, 0);
  assert.equal(way.buffers.size, BUFFERS);
});

test("after the audio thread was lost with its queue full, a new one plays from the place that is asked for", () => {
  const way = line();
  way.shelf.told({ id: 1, play: clock });
  for (let i = 0; i < 12; i += 1) way.steps.shift()();
  way.deliver();
  way.queue.begin(1);
  listen(way, RATE);
  way.deliver();
  assert.equal(way.queue.waiting.length, BUFFERS, "all buffers are in the queue that is lost");
  const old = { ...way };
  way.open();
  way.shelf.told({ id: 2, play: clock, at: 3 });
  way.queue.begin(2);
  // What still comes back from the old thread adds no buffer to those that go round.
  old.queue.begin(99);
  old.deliver();
  same(listen(way, 4 * RATE), 3 * RATE);
  assert.equal(way.buffers.size, BUFFERS);
  assert.equal(way.queue.missed, 0);
  // Lost again and again, for a night.
  for (let id = 3; id < 1000; id += 1) {
    way.open();
    way.shelf.told({ id, play: clock, at: id % 5 });
    way.queue.begin(id);
    way.deliver();
    assert.equal(way.queue.waiting.length, BUFFERS);
  }
});

test("a place that is not made yet is waited for, and the end is the end", () => {
  const way = line();
  way.shelf.told({ id: 1, play: clock, at: 9999 });
  way.queue.begin(1);
  way.deliver();
  assert.equal(way.queue.waiting.length, 0);
  way.make();
  assert.deepEqual(way.told.at(-1), { key: "clock-3", made: 1 });
  const heard = listen(way);
  assert.ok(way.queue.ended && heard.length <= 2);
  assert.equal(way.shelf.tapes.get("clock-3").stream, null); // the generator is given back
});

test("Genesis comes from elsewhere, is asked for once, and is played as it is", () => {
  const way = line();
  const genesis = { track: "genesis", version: 1 };
  way.shelf.told({ id: 1, play: genesis });
  way.shelf.told({ make: genesis });
  assert.deepEqual(way.told, [{ waits: genesis, key: "genesis-1" }]);
  way.shelf.told({ forget: "genesis-1" });
  way.shelf.told({ id: 1, play: genesis });
  assert.equal(way.told.length, 2);
  const wav = new Uint8Array(44 + 4 * RATE);
  const samples = new Int16Array(wav.buffer, 44);
  for (let i = 0; i < samples.length; i += 1) samples[i] = (i * 7919) % 30_000;
  way.shelf.told({ key: "genesis-1", wav });
  way.queue.begin(1);
  const heard = listen(way);
  assert.equal(heard.length, 2 * RATE);
  assert.ok(heard.every((x, i) => Math.abs(x * 32_767 - samples[i]) < 0.01));
});

/** An album whose tracks are short and count how many of them are open. */
function small() {
  const open = new Set();
  class Stream {
    constructor({ track, version }) {
      if (track !== "clock") throw new Error("no such track");
      Object.assign(this, { frames: 3 * RATE, left: 3 * RATE, value: version / 100 });
      open.add(this);
    }
    fill(block) {
      const frames = Math.min(this.left, block.length / 2);
      block.fill(this.value, 0, 2 * frames);
      this.left -= frames;
      return frames;
    }
    free() {
      assert.ok(open.delete(this), "freed twice");
    }
  }
  return { Stream, open };
}

test("a loop over more tracks than are kept needs no more memory after a thousand rounds than after one", () => {
  const module = small();
  const way = line(module);
  for (let id = 1; id <= 1000; id += 1) {
    const request = { track: "clock", version: 1 + (id % 5) };
    way.shelf.told({ id, play: request });
    way.shelf.told({ make: { track: "clock", version: 1 + ((id + 1) % 5) } });
    way.queue.begin(id);
    way.make();
    const heard = listen(way);
    assert.equal(heard.length, 6 * RATE);
    assert.ok(Math.abs(heard[1000] - (request.version / 100) * gain) < 1e-3, "the right track");
    assert.ok(way.shelf.tapes.size <= TAPES);
    assert.equal(module.open.size, 0);
  }
  assert.equal(way.queue.missed, 0);
  assert.ok(way.buffers.size <= BUFFERS);
});

test("Genesis, the dearest to make, is made once however many tracks the list has", () => {
  const way = line(small());
  const list = [{ track: "genesis", version: 1 }, ...[1, 2, 3, 4].map((version) => ({ track: "clock", version }))];
  const wav = new Uint8Array(44 + 4 * 3 * RATE);
  for (let id = 1; id <= 4 * list.length; id += 1) {
    way.shelf.told({ id, play: list[(id - 1) % list.length] });
    way.shelf.told({ make: list[id % list.length] });
    // The page makes it in another worker, where it is asked for.
    if (way.told.at(-1)?.waits) way.shelf.told({ key: "genesis-1", wav });
    way.queue.begin(id);
    way.make();
    assert.equal(listen(way).length, 6 * RATE);
    assert.ok(way.shelf.tapes.size <= TAPES);
  }
  assert.equal(way.told.filter((message) => message.waits).length, 1);
});

test("the track that is played is made before the one that comes next", () => {
  const way = line(small());
  way.shelf.told({ id: 1, play: { track: "clock", version: 1 } });
  way.steps.shift()(); // its first second: it begins
  way.shelf.told({ make: { track: "clock", version: 2 } });
  way.steps.shift()();
  assert.equal(way.told.at(-1).key, "clock-1");
  way.make();
  assert.equal(way.told.at(-1).key, "clock-2");
});

test("a request that cannot be played says why and leaves what is playing", () => {
  const way = line(small());
  way.shelf.told({ id: 1, play: { track: "clock", version: 1 } });
  way.make();
  assert.throws(() => way.shelf.told({ id: 2, play: { track: "drums" } }), /no such track/);
  way.queue.begin(1);
  assert.equal(listen(way).length, 6 * RATE);
  way.shelf.told({ rest: true });
  assert.equal(way.shelf.feeder.tape, null);
  assert.equal(keyOf({ track: "clock" }), "clock-1");
});

test("on the page tracks 2 and 3 are as loud as Genesis", () => {
  // -20 LUFS (tests/sound.rs) and -22.1 LUFS, which the record of Genesis says.
  for (const track of ["clock", "heartbeat"]) assert.ok(Math.abs(-20 + TRIM_DB[track] - (-22.1 + TRIM_DB.genesis)) < 0.05);
});

test("a tape keeps what is louder than full scale inside it", () => {
  const tape = new Tape(2);
  tape.write(new Float32Array([1.5, -1.5, 0.5, 0]), 2);
  assert.deepEqual([...tape.samples], [32767, -32767, 16383, 0]);
  const into = new Float32Array(8);
  assert.equal(tape.read(1, into), 1);
  assert.equal(tape.read(5, into), 0);
});
