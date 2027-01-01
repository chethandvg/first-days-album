// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The tracks that are made or being made, as whole tapes. Three are kept, as many as the album has; the one that was not asked
// for the longest goes first, so the album can go round for days. Genesis stays once it is there: to make it again would take a
// gigabyte and half a minute. One track is made at a time, a second of music in a step.

import { Feeder, Tape } from "./queue.js";

/** The tapes that are kept, about 50 MB each. */
export const TAPES = 3;
/** The frames a second. */
export const RATE = 44_100;

/** The name of a request, the same for all ways of writing it. */
export const keyOf = ({ track, version = 1 }) => `${track}-${version}`;
const GENESIS = keyOf({ track: "genesis" });

/** How much softer tracks 2 and 3 are played, in dB, so that they stand beside Genesis: -20 and -22.1 LUFS. */
export const TRIM_DB = { genesis: 0, clock: -2.1, heartbeat: -2.1 };

export class Shelf {
  /** @param {any} album the WebAssembly module
   *  @param {{ tell: (message: any, buffers?: ArrayBuffer[]) => void, later: (step: () => void) => void }} ways */
  constructor(album, { tell, later }) {
    Object.assign(this, { album, tell, later });
    /** @type {Map<string, { tape: Tape | null, stream: any, request: any, asked: boolean }>} the newest last */
    this.tapes = new Map();
    this.working = false;
    // Until there is a way to the audio thread, tracks are only made.
    this.connect(() => {});
  }

  /**
   * From now on the sound goes this way. A new way is needed when the audio thread was lost, and the buffers that were on the old
   * one are lost with it: so a new feeder begins to count from nothing. Gives it back: to it the buffers of this way return.
   * @param {(message: any, buffers: ArrayBuffer[]) => void} send
   */
  connect(send) {
    this.feeder?.rest();
    this.feeder = new Feeder(send);
    /** What is played as soon as its tape is there. */
    this.wanted = null;
    return this.feeder;
  }

  told(message) {
    if (message.rest) {
      this.wanted = null;
      this.feeder.rest();
    }
    if (message.wav) {
      this.put(message.key).tape = Tape.ofWav(message.wav);
      this.tell({ key: message.key, made: 1 });
    }
    if (message.forget) {
      this.tapes.delete(message.forget);
      if (this.wanted?.key === message.forget) this.wanted = null;
    }
    if (message.make) this.get(message.make);
    if (message.play) {
      this.get(message.play);
      this.wanted = { id: message.id, key: keyOf(message.play), at: message.at ?? 0, gain: 10 ** ((TRIM_DB[message.play.track] ?? 0) / 20) };
      this.feeder.rest();
    }
    this.go();
  }


  /** Makes room and puts an empty place on the shelf. */
  put(key, request) {
    const old = this.tapes.get(key);
    this.tapes.delete(key);
    const place = old ?? { tape: null, stream: null, request, asked: false };
    this.tapes.set(key, place);
    for (const [name, { stream }] of this.tapes) {
      if (this.tapes.size <= TAPES) break;
      if (name === GENESIS || name === this.wanted?.key || name === key || this.tapes.get(name).tape === this.feeder.tape) continue;
      stream?.free();
      this.tapes.delete(name);
      this.tell({ key: name, made: 0 });
    }
    return place;
  }

  /** The place of a track on the shelf; what is not there yet begins to be made. */
  get(request) {
    const key = keyOf(request);
    const place = this.put(key, request);
    if (!place.tape) {
      if (request.track === "genesis") {
        if (!place.asked) this.tell({ waits: request, key });
        place.asked = true;
      } else {
        place.stream = new this.album.Stream(request);
        place.tape = new Tape(place.stream.frames);
        this.block ??= new Float32Array(2 * RATE);
      }
    }
    return place;
  }

  /** Plays what is wanted once there is a second of it at its place, and makes the next second of music. */
  go() {
    const { wanted } = this;
    const tape = wanted && this.tapes.get(wanted.key)?.tape;
    if (tape) {
      const at = Math.min(Math.round(wanted.at * RATE), tape.frames - 1);
      if (tape.made >= Math.min(at + RATE, tape.frames)) {
        this.wanted = null;
        this.feeder.play(wanted.id, tape, at, wanted.gain);
      }
    }
    this.feeder.more();
    // The one that somebody waits for comes first, then the one that is played, then the newest.
    const open = [...this.tapes].filter(([, { stream }]) => stream);
    const next = open.find(([key]) => key === this.wanted?.key) ?? open.find(([, { tape }]) => tape === this.feeder.tape) ?? open.at(-1);
    if (!next || this.working) return;
    this.working = true;
    this.later(() => {
      this.working = false;
      this.step(...next);
      this.go();
    });
  }

  step(key, place) {
    if (!place.stream || this.tapes.get(key) !== place) return;
    const { tape, stream } = place;
    tape.write(this.block, stream.fill(this.block));
    if (tape.made === tape.frames) {
      stream.free();
      place.stream = null;
    }
    this.tell({ key, made: tape.made / tape.frames });
  }
}
