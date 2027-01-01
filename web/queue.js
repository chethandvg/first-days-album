// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The way of the sound from the worker to the loudspeaker. A Tape is a whole track in memory, filled ahead of time in the
// worker, so that the hand can go to any place in it. The Feeder cuts it into buffers, and the Queue plays them in the audio
// thread (the same queue as on the page of functional-music-generators). A set number of buffers goes round between the two,
// so days need no more memory than minutes. Nothing here needs a page.

/** Frames in one buffer: half a second at 44,100 a second. */
export const FRAMES = 22_050;
/** Buffers that go round: four seconds of music. */
export const BUFFERS = 8;

/** A whole track as 16-bit samples, left and right in turn. */
export class Tape {
  /** @param {number} frames */
  constructor(frames) {
    this.frames = frames;
    this.samples = new Int16Array(2 * frames);
    /** Frames that are there. */
    this.made = 0;
  }

  /** A tape from a 16-bit stereo WAV file with the plain header of 44 bytes. @param {Uint8Array} wav */
  static ofWav(wav) {
    const tape = Object.create(Tape.prototype);
    tape.samples = new Int16Array(wav.buffer, wav.byteOffset + 44, (wav.byteLength - 44) >> 1);
    tape.frames = tape.made = tape.samples.length / 2;
    return tape;
  }

  /** Adds the next frames. @param {Float32Array} block @param {number} frames */
  write(block, frames) {
    for (let i = 0; i < 2 * frames; i += 1) this.samples[2 * this.made + i] = Math.max(-1, Math.min(1, block[i])) * 32_767;
    this.made += frames;
  }

  /** Copies frames from a place on, `gain` times as loud, and gives their number. @param {number} at @param {Float32Array} into */
  read(at, into, gain = 1) {
    const frames = Math.max(0, Math.min(into.length / 2, this.made - at));
    const scale = gain / 32_767;
    for (let i = 0; i < 2 * frames; i += 1) into[i] = this.samples[2 * at + i] * scale;
    return frames;
  }
}

/** Hands a tape to the audio thread, buffer by buffer. `send(message, buffers)` passes a message on and gives the buffers away. */
export class Feeder {
  /** @param {(message: any, buffers: ArrayBuffer[]) => void} send */
  constructor(send) {
    this.send = send;
    this.tape = null;
    this.id = 0;
    this.at = 0;
    this.gain = 1;
    this.count = 0;
    this.free = [];
  }

  /** From now on this tape, from a frame on. What was on its way is thrown away by the queue. */
  play(id, tape, at = 0, gain = 1) {
    Object.assign(this, { id, tape, gain, at: Math.max(0, Math.min(Math.floor(at), tape.frames - 1)) });
    this.more();
  }

  /** Nothing more to give; the buffers wait for the next tape. */
  rest() {
    this.tape = null;
  }

  /** A buffer has been played or thrown away and comes back. */
  back(buffer) {
    this.free.push(buffer);
    this.more();
  }

  /** Sends what there is: whole buffers while the tape is being made, and at its end the rest. */
  more() {
    while (this.tape && (this.free.length || this.count < BUFFERS)) {
      const { tape, at } = this;
      const wanted = Math.min(FRAMES, tape.frames - at);
      if (tape.made - at < wanted) return;
      const buffer = this.free.pop() ?? ((this.count += 1), new ArrayBuffer(2 * FRAMES * 4));
      const frames = tape.read(at, new Float32Array(buffer).subarray(0, 2 * wanted), this.gain);
      this.at += frames;
      const last = this.at === tape.frames;
      if (last) this.tape = null;
      this.send({ id: this.id, buffer, frames, last }, [buffer]);
    }
  }
}

/** Plays the buffers in the order in which they came. */
export class Queue {
  /** @param {(buffer: ArrayBuffer) => void} giveBack */
  constructor(giveBack) {
    this.giveBack = giveBack;
    this.waiting = [];
    this.id = 0;
    this.empty();
  }

  empty() {
    this.at = 0;
    /** Frames played of this request. */
    this.played = 0;
    /** Frames for which there was nothing to play although the piece goes on. */
    this.missed = 0;
    this.ended = false;
    this.tail = [0, 0];
    this.rise = 1;
  }

  /** From now on only the buffers of this request count. A request's number is higher than those before it. */
  begin(id) {
    if (id <= this.id) return;
    this.id = id;
    this.empty();
    const old = this.waiting;
    this.waiting = [];
    for (const { buffer } of old) this.giveBack(buffer);
  }

  push({ id, buffer, frames, last }) {
    // The first buffer of a request may overtake the page's word that it begins.
    this.begin(id);
    if (id === this.id) this.waiting.push({ buffer, samples: new Float32Array(buffer), frames, last });
    else this.giveBack(buffer);
  }

  /** Fills one block for each ear. If nothing has come in time the last sample sinks to zero, and the music comes back softly. */
  play(left, right) {
    for (let i = 0; i < left.length; i += 1) {
      const now = this.waiting[0];
      if (!now) {
        if (!this.ended && this.played > 0) {
          this.missed += 1;
          this.rise = 0;
        }
        left[i] = this.tail[0] *= 0.99;
        right[i] = this.tail[1] *= 0.99;
        continue;
      }
      left[i] = this.tail[0] = now.samples[2 * this.at] * this.rise;
      right[i] = this.tail[1] = now.samples[2 * this.at + 1] * this.rise;
      if (this.rise < 1) this.rise = Math.min(1, this.rise + 1 / 512);
      this.at += 1;
      this.played += 1;
      if (this.at === now.frames) {
        this.at = 0;
        this.ended = now.last;
        this.waiting.shift();
        this.giveBack(now.buffer);
      }
    }
  }
}
