// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// worker.js and worklet.js as they are, with real message ports between them: that a new audio thread gets sound after the old one
// was lost while it was full.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { after, test } from "node:test";

register("./stand-in/hooks.mjs", import.meta.url);

const said = [];
/** The processors that worklet.js registers, each as the browser would make it: with a port to the page. */
let Processor;
Object.assign(globalThis, {
  onmessage: null,
  postMessage: (message) => said.push(message),
  fetch: async (from) => new Response(readFileSync(new URL(String(from.url ?? from))), { headers: { "Content-Type": "application/wasm" } }),
  AudioWorkletProcessor: class {
    port = { postMessage() {} };
  },
  registerProcessor: (_, made) => (Processor = made),
  currentTime: 0,
  sampleRate: 44_100,
});
await import("../worker.js");
await import("../worklet.js");

const open = [];
after(() => open.forEach((port) => port.close()));

/** A new audio thread with its way to the worker, as Player.open makes it. */
function thread() {
  const { port1, port2 } = new MessageChannel();
  open.push(port1, port2);
  globalThis.onmessage({ data: { port: port1 } });
  const processor = new Processor();
  processor.port.onmessage({ data: { port: port2 } });
  return processor;
}

/** Plays until something is heard, for at most so many seconds, and gives the loudest sample. */
async function heard(processor, most = 20) {
  const out = [new Float32Array(128), new Float32Array(128)];
  const until = performance.now() + 1000 * most;
  while (performance.now() < until) {
    for (let i = 0; i < 400; i += 1) {
      processor.process([], [out]);
      const loud = Math.max(...out[0]);
      if (loud > 0.005) return loud;
    }
    await new Promise((done) => setTimeout(done, 5));
  }
  return 0;
}

test("a new audio thread gets the sound after the old one was lost with all buffers in it", async () => {
  const clock = { track: "clock", version: 3 };
  const first = thread();
  first.port.onmessage({ data: { id: 1 } });
  await globalThis.onmessage({ data: { id: 1, play: clock, at: 0 } });
  assert.ok((await heard(first)) > 0);
  // The loudspeaker is gone: nobody plays any more, and the queue fills until every buffer lies in it.
  const until = performance.now() + 20_000;
  while (first.queue.waiting.length < 8 && performance.now() < until) await new Promise((done) => setTimeout(done, 20));
  assert.equal(first.queue.waiting.length, 8);
  const second = thread();
  second.port.onmessage({ data: { id: 2 } });
  await globalThis.onmessage({ data: { id: 2, play: clock, at: 2 } });
  assert.ok((await heard(second)) > 0, "the new audio thread is silent");
  assert.equal(second.queue.id, 2);
  assert.ok(said.every((message) => !message.problem), JSON.stringify(said.find((message) => message.problem)));
});
