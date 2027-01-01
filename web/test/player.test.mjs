// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The player against a browser's audio that follows the rules of the Web Audio standard, as far as the player asks for it.

import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { Player, askPlayback } from "../player.js";

/** An AudioParam as the standard describes it, with only what the player uses. */
class Param {
  constructor(value) {
    this.value = value;
    this.events = [];
  }
  cancelScheduledValues(t) {
    this.events = this.events.filter((e) => e.t < t);
  }
  add(kind, v, t) {
    assert.ok(this.events.every((e) => e.t <= t), "events in order");
    this.events.push({ kind, v, t });
  }
  setValueAtTime(v, t) {
    this.add("set", v, t);
  }
  linearRampToValueAtTime(v, t) {
    this.add("lin", v, t);
  }
  at(t) {
    const before = this.events.findLast((e) => e.t <= t);
    const next = this.events.find((e) => e.t > t);
    if (!before) return this.value;
    if (!next || next.kind === "set") return before.v;
    const x = (t - before.t) / (next.t - before.t);
    return before.v + (next.v - before.v) * x;
  }
}

let workers;
let contexts;
let player;
let states;
let told;
beforeEach(() => {
  [workers, contexts, states, told] = [[], [], [], []];
  class Port {
    sent = [];
    postMessage(message) {
      this.sent.push(message);
    }
  }
  class Context extends EventTarget {
    constructor(options) {
      super();
      Object.assign(this, { options, state: "suspended", currentTime: 5, free: true, audioWorklet: { addModule: async () => {} } });
      contexts.push(this);
    }
    change(state) {
      this.state = state;
      this.dispatchEvent(new Event("statechange"));
    }
    async resume() {
      if (!this.free) throw new Error("InvalidStateError");
      this.change("running");
    }
    async suspend() {
      this.change("suspended");
    }
    async close() {
      this.change("closed");
    }
  }
  const node = () => Object.assign(new Port(), { port: new Port(), connect: (to) => to, disconnect() {} });
  Object.assign(globalThis, {
    AudioContext: Context,
    AudioWorkletNode: function () {
      return node();
    },
    GainNode: function (_, { gain = 1 } = {}) {
      return Object.assign(node(), { gain: Object.assign(new Param(gain), { setTargetAtTime() {} }) });
    },
    Worker: class extends Port {
      constructor(url) {
        super();
        this.name = String(url).split("/").at(-1);
        workers.push(this);
      }
      terminate() {
        this.ended = true;
      }
    },
    MessageChannel: class {
      port1 = new Port();
      port2 = new Port();
    },
  });
  player = new Player(0.3);
  player.addEventListener("change", () => states.push(player.state));
  player.addEventListener("problem", ({ detail }) => told.push(detail));
});
afterEach(() => clearInterval(player.genesis?.timer));

const CLOCK = { track: "clock", version: 1 };
/** The audio thread says that it has played so many seconds. */
const heard = (seconds, more = {}) => player.told({ id: player.id, played: 44_100 * seconds, at: player.context.currentTime, ...more });

test("a press asks for the track, and it comes in softly once it is made", async () => {
  await player.play(CLOCK, 270);
  assert.equal(contexts[0].options.sampleRate, 44_100);
  assert.deepEqual(states, ["waiting"]);
  assert.deepEqual(workers[0].sent.at(-1), { id: 1, play: CLOCK, at: 0 });
  assert.equal(player.fade.gain.at(9), 0);
  heard(0.2);
  assert.deepEqual(states, ["waiting", "playing"]);
  assert.equal(player.fade.gain.at(5.1), 1);
  assert.ok(player.fade.gain.at(5.01) < 0.5);
  player.context.currentTime = 6;
  assert.ok(Math.abs(player.position - 1.2) < 1e-9);
  heard(270, { ended: true });
  assert.equal(player.state, "over");
  assert.equal(player.position, 270);
});

test("a press that is taken back while the sound is still being opened does no harm", async () => {
  player.unlock();
  await player.stop();
  assert.equal(player.state, "idle");
  await player.play(CLOCK, 270);
  assert.equal(contexts.length, 1);
  assert.equal(player.state, "waiting");
});

test("another place is another request, and a word of the old one counts no more", async () => {
  await player.play(CLOCK, 270);
  heard(3);
  await player.seek(200);
  assert.deepEqual(workers[0].sent.at(-1), { id: 2, play: CLOCK, at: 200 });
  player.told({ id: 1, played: 44_100 * 4, at: 5 });
  assert.equal(player.position, 200);
  heard(1);
  assert.equal(player.position, 201);
  await player.pause();
  await player.seek(9999);
  assert.equal(player.state, "paused");
  assert.equal(player.position, 269);
  await player.stop();
  assert.deepEqual([player.state, player.position], ["idle", 0]);
  assert.deepEqual(workers[0].sent.at(-1), { rest: true });
});

test("when a call or another app stops the sound, the player says so, and one tap brings it back", async () => {
  await player.play(CLOCK, 270);
  heard(1);
  player.context.free = false;
  player.context.change("interrupted");
  assert.equal(player.state, "paused");
  assert.match(told[0], /stopped from outside/);
  await player.resume();
  assert.equal(player.state, "paused");
  assert.match(told[1], /cannot go on yet/);
  player.context.free = true;
  await player.resume();
  assert.equal(player.state, "playing");
  // It comes back from silence and not at once at its full level.
  assert.ok(player.fade.gain.at(5.02) < 0.1 && player.fade.gain.at(5.5) === 1);
  // What the player stops itself is no news, and the device does not wake what somebody has paused here.
  await player.pause();
  assert.equal(told.length, 2);
  player.context.change("running");
  assert.equal(player.state, "paused");
});

test("what nobody wants any more by the time the device gives the sound back stays silent", async () => {
  for (const [way, state] of [["pause", "paused"], ["stop", "idle"]]) {
    await player.play(CLOCK, 270);
    heard(1);
    player.context.currentTime += 4;
    player.context.free = false;
    player.context.change("interrupted");
    const done = player[way]();
    player.context.free = true;
    player.context.change("running");
    await done;
    const now = player.context.currentTime;
    assert.deepEqual([player.state, player.context.state, player.fade.gain.at(now + 1)], [state, "suspended", 0], way);
  }
});

test("when the device gives the sound back by itself, it comes back from silence; a track that was awaited is awaited again", async () => {
  await player.play(CLOCK, 270);
  player.context.change("interrupted");
  player.context.change("running");
  assert.deepEqual(states, ["waiting", "paused", "waiting"]);
  heard(1);
  player.context.currentTime = 9;
  assert.equal(player.fade.gain.at(9), 1);
  player.context.change("interrupted");
  player.context.change("running");
  assert.equal(player.state, "playing");
  assert.ok(player.fade.gain.at(9.02) < 0.1 && player.fade.gain.at(9.5) === 1);
});

test("when the sound device is gone for good, a new one that runs at once waits until its graph is made", async () => {
  await player.play({ track: "clock", version: 1 }, 253);
  player.told({ id: player.id, played: 44100, at: 5 });
  assert.equal(player.state, "playing");
  await contexts[0].close();
  assert.equal(player.state, "paused");
  player.close();
  // The page may play already, so the new context runs before anything stands in it.
  let made;
  const Old = globalThis.AudioContext;
  globalThis.AudioContext = class extends Old {
    constructor(options) {
      super(options);
      this.audioWorklet = { addModule: () => new Promise((done) => (made = done)) };
    }
  };
  const again = player.play({ track: "clock", version: 1 }, 253, 2);
  contexts[1].change("running");
  assert.equal(player.state, "paused", "nothing is heard yet");
  made();
  await again;
  assert.equal(player.state, "waiting");
  player.told({ id: player.id, played: 1024, at: 5 });
  assert.equal(player.state, "playing");
});

test("Genesis is made in a worker that is ended, and how far it is never says that it is done", async () => {
  await player.play({ track: "genesis" }, 308);
  const main = workers[0];
  main.onmessage({ data: { waits: { track: "genesis" }, key: "genesis-1" } });
  const genesis = workers[1];
  assert.equal(genesis.name, "genesis.js");
  assert.equal(player.made.get("genesis-1"), 0, "it is said at once that it is being made");
  main.onmessage({ data: { waits: { track: "genesis" }, key: "genesis-1" } });
  assert.equal(workers.length, 2);
  genesis.onmessage({ data: { seconds: 0.001 } });
  await new Promise((done) => setTimeout(done, 600));
  assert.equal(player.made.get("genesis-1"), 0.98);
  const wav = new Uint8Array(48);
  genesis.onmessage({ data: { wav, manifest: { layers: [] } } });
  assert.ok(genesis.ended);
  assert.equal(player.genesis, null);
  assert.deepEqual(main.sent.at(-1), { key: "genesis-1", wav });
  main.onmessage({ data: { key: "genesis-1", made: 1 } });
  assert.equal(player.made.get("genesis-1"), 1);
});

test("where Genesis finds no room it is said, and the worker is ended", async () => {
  await player.play({ track: "genesis" }, 308);
  workers[0].onmessage({ data: { waits: { track: "genesis" }, key: "genesis-1" } });
  workers[1].onmessage({ data: { problem: "memory access out of bounds" } });
  assert.ok(workers[1].ended);
  assert.equal(player.state, "idle");
  assert.match(told[0], /1.1 GB/);
  assert.ok(player.failed.has("genesis-1") && !player.made.has("genesis-1"));
  assert.deepEqual(workers[0].sent.at(-1), { forget: "genesis-1" });
  // Whoever presses Play again gets another try.
  await player.play({ track: "genesis" }, 308);
  assert.equal(player.failed.size, 0);
});

test("after a fault in the worker the next press makes a new one", async () => {
  await player.play(CLOCK, 270);
  workers[0].onerror(new Event("error"));
  assert.ok(workers[0].ended);
  assert.equal(player.state, "idle");
  assert.match(told[0], /Press Play/);
  await player.play(CLOCK, 270);
  assert.equal(workers.length, 2);
  assert.equal(contexts.length, 2);
  assert.ok(workers[1].sent.some((m) => m.port), "it has the way to the audio thread");
});

test("after a fault in the audio thread the next press makes a new one, with a new way to it", async () => {
  await player.play(CLOCK, 270);
  heard(20);
  const [node, context] = [player.node, player.context];
  node.onprocessorerror();
  assert.deepEqual([player.state, context.state], ["idle", "closed"]);
  assert.match(told[0], /Press Play again/);
  // There is nothing to be made softer now; the next one begins as soft as was asked for.
  player.volume = 0.5;
  await player.play(CLOCK, 270);
  assert.equal(player.level.gain.value, 0.5);
  assert.ok(player.node !== node && contexts.length === 2);
  assert.equal(workers.length, 1);
  assert.equal(workers[0].sent.filter((m) => m.port).length, 2);
  heard(1);
  assert.equal(player.state, "playing");
  // A word of the node that is gone stops nothing.
  node.onprocessorerror();
  assert.equal(player.state, "playing");
});

test("the sound is asked for as that of a music player, where a browser knows such a thing", () => {
  const session = { type: "auto" };
  askPlayback(session);
  assert.equal(session.type, "playback");
  askPlayback(undefined);
  askPlayback(Object.freeze({ type: "auto" }));
});
