// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// "Where does this note come from?": the notes of a moment, and each in words. Nothing here needs a page.

const NAMES = ["C", "C sharp", "D", "E flat", "E", "F", "F sharp", "G", "A flat", "A", "B flat", "B"];

/** No note of the album is longer than this, in seconds. */
export const LONGEST_S = 120;

/** The name of the nearest key, with its octave: 440 Hz is A4. */
export function noteName(hz) {
  const midi = Math.round(69 + 12 * Math.log2(hz / 440));
  return `${NAMES[((midi % 12) + 12) % 12]}${Math.floor(midi / 12) - 1}`;
}

/** The index of the first event at or after a second, in a list in the order of time. */
export function firstAt(events, second) {
  let [low, high] = [0, events.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (events[middle].t < second) low = middle + 1;
    else high = middle;
  }
  return low;
}

/**
 * The notes of a moment, at most `most`: those that have just begun and those that are still held, one for each part and pitch. First
 * the ones with measured data behind them, then the newest. With `side`, from 0 (low) to 1 (high), the ones nearest to that pitch first.
 * Where nothing sounds, the last note before.
 */
export function notesAt(events, second, { most = 6, side } = {}) {
  const until = firstAt(events, second + 0.06);
  const found = new Map();
  for (let i = until - 1; i >= 0 && events[i].t > second - LONGEST_S; i -= 1) {
    const e = events[i];
    const begun = second - e.t < 0.7;
    const held = e.t + (e.dur ?? 0) > second;
    const key = `${e.part} ${Math.round(e.hz ?? 0)} ${e.drum ?? ""}`;
    if ((begun || held) && !found.has(key)) found.set(key, e);
  }
  const list = found.size || !until ? [...found.values()] : [events[until - 1]];
  const pitches = list.filter((e) => e.hz).map((e) => Math.log2(e.hz));
  const [low, high] = [Math.min(...pitches), Math.max(...pitches)];
  const away = (e) => (side === undefined || !e.hz || high === low ? 1 : Math.abs((Math.log2(e.hz) - low) / (high - low) - side));
  const measured = (e) => (/^(bio|album|egg):/.test(e.claim ?? "") ? 0 : 1);
  return list.sort((a, b) => away(a) - away(b) || measured(a) - measured(b) || b.t - a.t).slice(0, most);
}

const large = (text) => `${text.slice(0, 1).toUpperCase()}${text.slice(1)}`;

/**
 * A note in plain words: `title`, what it is; `text`, where it comes from; and `reason`, the composer's own words for a composed note,
 * which are for people who read music. `layer` is the note's part in the manifest. Genesis has none here: its parts have plain names.
 */
export function tell(event, layer) {
  const name = layer?.name ?? event.part;
  const title = event.hz ? `${noteName(event.hz)}, ${event.hz.toFixed(1)} Hz · ${name}` : large(name);
  const why = event.why ?? "";
  // What stands in brackets at the end is the method, such as the formula of a rhythm: it is in the score and in the manifest.
  if (event.claim || !layer) return { title, text: `${large(why.split(" (")[0])}.`, reason: "" };
  return { title, text: `${layer.legend} This one was composed by a program and carries no number.`, reason: why && `${large(why)}.` };
}

/** Where a claim is explained. */
const LEDGERS = {
  bio: "https://github.com/chethandvg/biological-rhythms-dataset#claims-and-evidence",
  egg: "https://github.com/chethandvg/egg-activation-models#claims-and-evidence",
  genesis: "https://github.com/chethandvg/fertilization-sonification#claims-and-evidence",
  album: "https://github.com/chethandvg/first-days-album#claims-and-evidence",
};
export const ledgerOf = (claim) => LEDGERS[claim?.split(":")[0]];

/** `2:05` for 125 seconds. */
export const clock = (seconds) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds) % 60).padStart(2, "0")}`;

/** What is said at a second: the last mark before it, the large letters, which also count, and the movement it stands in. */
export function wordsAt(piece, second) {
  const last = (list) => list.findLast((m) => m.t <= second + 0.05) ?? list[0];
  const k = Math.max(0, piece.movements.findLastIndex((m) => m.start_s <= second + 0.01));
  return { mark: last(piece.marks), label: last(piece.labels).text, movement: piece.movements[k], index: k };
}
