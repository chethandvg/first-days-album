// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// Makes the tracks, ahead of time. The page sends { port }, the way to the audio thread, again whenever that one is new, and then
//   { make: request }            get a track ready, in the background
//   { id, play: request, at }    play it from a second on, as soon as there is enough of it
//   { rest: true }               give the audio thread nothing more
//   { key, wav }                 a track that was made elsewhere: Genesis, by genesis.js
//   { forget: key }              it could not be made; the next one who wants it asks again
// and hears { key, made } from 0 to 1, { waits: request } for a track that has to come from elsewhere, and { problem }.

import init, * as album from "./wasm/first_days_album_wasm.js";
import { Shelf } from "./shelf.js";

const ready = init();
let last;
const shelf = new Shelf(album, {
  tell: (message, buffers = []) => postMessage(message, buffers),
  // The next step comes after whatever the page has asked for in the meantime.
  later: (step) => setTimeout(step, 0),
});

onmessage = async ({ data }) => {
  if (data.port) {
    const { port } = data;
    const feeder = shelf.connect((message, buffers) => port.postMessage(message, buffers));
    port.onmessage = (message) => feeder.back(message.data);
    last?.close();
    last = port;
    return;
  }
  try {
    await ready;
    shelf.told(data);
  } catch (error) {
    postMessage({ id: data.id, problem: String(error?.message ?? error) });
  }
};
