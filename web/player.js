// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The player behind the page and the installation: workers, audio thread, volume, place. It sends "change" when its state
// changes, "time" about ten times a second, "making" while a track is being made, and "problem" with a text in `detail`.

import { RATE, keyOf } from "./shelf.js";

/** Asks for the sound of a music player where the browser knows kinds of sound (the call of web-audio-kit's askPlayback). */
export function askPlayback(session = globalThis.navigator?.audioSession) {
  try {
    if (session) session.type = "playback";
  } catch {
    // It plays as any page does.
  }
}

export class Player extends EventTarget {
  constructor(volume) {
    super();
    this.loud = volume;
    this.id = 0;
    /** "idle", "waiting" (the track is not made yet), "playing", "paused" or "over" */
    this.state = "idle";
    /** What is played: a request, and its length in seconds. */
    this.request = null;
    this.seconds = 0;
    this.mark = null;
    this.from = 0;
    this.fade = null;
    /** The share of each track that is made, by its key, from 0 to 1. */
    this.made = new Map();
    this.genesis = null;
    /** The keys of tracks that could not be made here. */
    this.failed = new Set();
    /** Whether somebody wants sound: from Play or Go on until Pause, Stop, the end or a fault. */
    this.wanted = false;
  }

  /** The maker of the tracks. It needs no sound yet, so a track can be got ready before anybody has pressed Play. */
  get worker() {
    if (!this.maker) {
      this.maker = new Worker(new URL("worker.js", import.meta.url), { type: "module" });
      this.maker.onmessage = ({ data }) => this.heard(data);
      this.maker.onerror = () => {
        // A worker with a fault in it is not used again; the next press of Play makes a new one.
        this.maker.terminate();
        this.maker = null;
        this.close();
        this.made.clear();
        this.fail("The music could not be made: the page's files did not load completely, or the memory was not enough. Press Play to try again.");
      };
    }
    return this.maker;
  }

  heard(data) {
    if (data.problem && (data.id === undefined || data.id === this.id)) this.fail(data.problem);
    if (data.waits) this.renderGenesis(data.key);
    if (data.made !== undefined) this.progress(data.key, data.made);
  }

  progress(key, share) {
    this.made.set(key, share);
    this.dispatchEvent(new CustomEvent("making", { detail: { key, share } }));
  }

  /** Genesis is rendered as a whole, in a worker of its own that is ended afterwards, for it needs a gigabyte. */
  renderGenesis(key) {
    if (this.genesis) return;
    const begin = performance.now();
    const worker = new Worker(new URL("genesis.js", import.meta.url), { type: "module" });
    const end = () => {
      clearInterval(this.genesis?.timer);
      worker.terminate();
      this.genesis = null;
    };
    const failed = (text) => {
      end();
      this.failed.add(key);
      this.made.delete(key);
      this.worker.postMessage({ forget: key });
      this.fail(`Genesis could not be made here: ${text} It needs about 1.1 GB of memory. The other tracks need far less.`);
    };
    // How far it is can only be told from the time: it is a guess, and never says that it is done.
    this.genesis = { seconds: 40, timer: setInterval(() => this.progress(key, Math.min(0.98, (performance.now() - begin) / 1000 / this.genesis.seconds)), 500) };
    this.progress(key, 0); // it is said at once that it is being made
    worker.onmessage = ({ data }) => {
      if (data.problem) failed(data.problem);
      else if (data.seconds) this.genesis.seconds = data.seconds;
      else {
        end();
        this.manifest = data.manifest;
        this.worker.postMessage({ key, wav: data.wav }, [data.wav.buffer]);
      }
    };
    worker.onerror = (event) => failed(event.message ?? "the page's files did not load completely.");
  }

  /** Gets a track ready in the background. */
  prepare(request) {
    this.worker.postMessage({ make: request });
  }

  /** To be called in a press: browsers let a page make sound only then, and the first note may come later. */
  unlock() {
    this.wanted = true;
    this.opening ??= this.open();
    this.opening.then(() => this.context?.resume()).catch(() => {});
  }

  /** The audio graph, made at the first press of Play, as browsers ask. */
  async open() {
    if (!globalThis.AudioContext) throw new Error("it has no Web Audio, which makes the sound here.");
    this.context = new AudioContext({ sampleRate: RATE, latencyHint: "playback" });
    const { context } = this;
    context.addEventListener("statechange", () => context === this.context && this.watch());
    await context.audioWorklet.addModule(new URL("worklet.js", import.meta.url));
    const node = new AudioWorkletNode(context, "first-days", { numberOfInputs: 0, outputChannelCount: [2] });
    this.fade = new GainNode(context, { gain: 0 });
    this.level = new GainNode(context, { gain: this.loud });
    node.connect(this.fade).connect(this.level).connect(context.destination);
    node.port.onmessage = ({ data }) => this.told(data);
    node.onprocessorerror = () => {
      if (context !== this.context) return;
      // This node never sounds again: the next press of Play makes a new one.
      this.close();
      this.fail("The sound stopped because of a fault in the audio thread. Press Play again.");
    };
    this.node = node;
    const { port1, port2 } = new MessageChannel();
    this.worker.postMessage({ port: port1 }, [port1]);
    node.port.postMessage({ port: port2 }, [port2]);
  }

  /** Lets go of the audio graph; the next `play` makes a new one. */
  close() {
    this.opening = undefined;
    this.node?.disconnect();
    this.node = this.fade = this.level = null;
    const { context } = this;
    // First no longer ours: that it closes is then no news.
    this.context = null;
    context?.close().catch(() => {});
  }

  /** The device has taken the sound away, or given it back. What nobody wants any more by then stays silent. */
  watch() {
    const running = this.context.state === "running";
    if (running && !this.wanted) {
      this.to(0, 0.01);
      this.context.suspend().catch(() => {});
    } else if (["playing", "waiting"].includes(this.state) && !running) {
      this.become("paused");
      this.tell("The sound was stopped from outside, perhaps by a call or another app. Go on brings it back.");
    } else if (this.state === "paused" && running && this.fade) this.goOn();
    // Without a fade it is a new context that begins to run while its graph is still being made: `play` goes on from there.
  }

  /** A track that was heard rises again; one that was still awaited is awaited again. */
  goOn() {
    if (this.mark) this.rise();
    this.become(this.mark ? "playing" : "waiting");
  }

  /** From silence, also where the device has cut the sound off at its full level. */
  rise() {
    const now = this.context.currentTime;
    this.to(0, 0.01);
    this.fade.gain.linearRampToValueAtTime(1, now + 0.4);
    this.way = { from: 0, to: 1, begin: now + 0.01, end: now + 0.4 };
  }

  tell(text) {
    this.dispatchEvent(new CustomEvent("problem", { detail: text }));
  }

  become(state) {
    this.state = state;
    this.dispatchEvent(new Event("change"));
  }

  fail(text) {
    this.wanted = false;
    this.become("idle");
    this.tell(text);
  }

  /** Moves the fade to a level in a straight line and waits until it is there. */
  async to(level, seconds) {
    // Also while the graph is still being made.
    if (!this.fade) return;
    const { gain } = this.fade;
    const now = this.context.currentTime;
    // The value of a gain on its way: Firefox tells it only like this.
    const { from = 0, to = 0, begin = 0, end = 0 } = this.way ?? {};
    const held = now >= end ? to : from + ((to - from) * Math.max(0, now - begin)) / (end - begin);
    this.way = { from: held, to: level, begin: now, end: now + seconds };
    gain.cancelScheduledValues(now);
    gain.setValueAtTime(held, now);
    gain.linearRampToValueAtTime(level, now + seconds);
    if (level === 0 && this.context.state === "running") await new Promise((done) => setTimeout(done, seconds * 1000 + 30));
  }

  /** Plays a track from a second on. What was playing fades out first; it comes in softly. */
  async play(request, seconds, at = 0) {
    this.id += 1;
    const mine = this.id;
    const sounded = this.state === "playing";
    this.wanted = true;
    this.failed.delete(keyOf(request));
    askPlayback();
    try {
      this.opening ??= this.open();
      await this.opening;
      await this.to(0, sounded ? 0.25 : 0.01);
      if (mine !== this.id) return;
      Object.assign(this, { request, seconds, from: at, mark: null, hushed: true });
      this.node.port.postMessage({ id: mine });
      this.worker.postMessage({ id: mine, play: request, at });
      await this.context.resume();
      if (mine === this.id) this.become("waiting");
    } catch (error) {
      if (mine !== this.id) return;
      this.close();
      this.fail(`This browser could not start the sound: ${error.message}`);
    }
  }

  /** Goes to another second of the same track. */
  async seek(at) {
    if (!this.request) return;
    const paused = this.state === "paused";
    await this.play(this.request, this.seconds, Math.max(0, Math.min(at, this.seconds - 1)));
    if (paused) await this.pause();
  }

  async pause() {
    this.wanted = false;
    if (!["playing", "waiting"].includes(this.state)) return;
    this.become("paused");
    await this.to(0, 0.3);
    if (this.state === "paused") await this.context.suspend();
  }

  async resume() {
    if (this.state !== "paused") return;
    askPlayback();
    this.wanted = true;
    try {
      await this.context.resume();
    } catch {
      // Whoever has the sound now does not give it back yet: the state says so.
    }
    if (this.context.state !== "running") return this.tell("The sound cannot go on yet. End the call or stop the other app, and try again.");
    if (this.state === "paused") this.goOn();
  }

  /** Silence, and nothing is kept of the place. */
  async stop() {
    this.id += 1;
    const mine = this.id;
    this.wanted = false;
    if (this.state !== "idle") this.become("idle");
    await this.to(0, 0.6);
    if (mine !== this.id) return;
    this.maker?.postMessage({ rest: true });
    this.node?.port.postMessage({ id: mine });
    this.mark = null;
    this.from = 0;
    if (this.context?.state === "running") await this.context.suspend();
  }

  /** From 0 to 1. */
  set volume(value) {
    this.loud = value;
    this.level?.gain.setTargetAtTime(value, this.context.currentTime, 0.05);
  }

  /** The second of the track that is heard now. */
  get position() {
    if (!this.mark || !this.context) return this.from;
    const since = this.state === "over" ? 0 : this.context.currentTime - this.mark.at;
    return Math.max(this.from, Math.min(this.seconds, this.from + this.mark.played / RATE + since - (this.context.outputLatency || 0)));
  }

  /** What the audio thread says: which track, how much of it was played, and whether it is over. */
  told(mark) {
    if (mark.id !== this.id || !mark.played) return;
    this.mark = mark;
    if (this.hushed) {
      this.hushed = false;
      if (this.wanted) this.to(1, this.from ? 0.4 : 0.05);
    }
    if (this.state === "waiting") this.become("playing");
    if (this.state === "playing" && mark.ended) {
      this.wanted = false;
      this.become("over");
      // What still rings in the loudspeaker's buffer is let out before the audio thread rests.
      setTimeout(() => this.state === "over" && this.context?.suspend(), 500);
    }
    this.dispatchEvent(new Event("time"));
  }
}

export { keyOf };
