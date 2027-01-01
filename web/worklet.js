// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The audio thread: plays what the worker sends, and says about five times a second how far it is.

import { Queue } from "./queue.js";

registerProcessor("first-days", class extends AudioWorkletProcessor {
  constructor() {
    super();
    this.blocks = 0;
    this.port.onmessage = ({ data }) => {
      if (data.port) {
        this.queue = new Queue((buffer) => data.port.postMessage(buffer, [buffer]));
        data.port.onmessage = (message) => this.queue.push(message.data);
      } else {
        this.queue.begin(data.id);
      }
    };
  }

  process(_, [out]) {
    if (!this.queue) return true;
    const { queue } = this;
    const before = queue.ended;
    queue.play(out[0], out[1] ?? out[0]);
    this.blocks += 1;
    if (this.blocks % 64 === 0 || queue.ended !== before) {
      // The time of the frame after this block.
      this.port.postMessage({ id: queue.id, played: queue.played, at: currentTime + out[0].length / sampleRate, missed: queue.missed, ended: queue.ended });
    }
    return true;
  }
});
