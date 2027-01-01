// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The full screen for a room: large pictures and letters, no controls, a QR code. What runs when is decided in show.js; here it
// is only shown. The desk for whoever looks after the machine goes away by itself.

import { pieceFrom } from "@chethandvg/visuals-core";
import { wordsAt } from "./notes.js";
import { qrPath } from "./qr.js";
import { keyOf } from "./shelf.js";
import { CARE_S, Show, TITLE_S, addressFor, drift } from "./show.js";

const $ = (id) => document.getElementById(id);
/** Seconds after which the desk and the pointer go away. */
const DESK_S = 20;
/** Milliseconds for which a finger has to be held to bring the desk back once the sound is on. */
const HOLD = 3000;
/** Remembers that somebody pressed Start, so that the sound comes back after the machine was switched off at night. */
const KEY = "first-days-sound";
const memory = (value) => {
  try {
    if (value === undefined) return localStorage.getItem(KEY) === "on";
    localStorage.setItem(KEY, value ? "on" : "off");
  } catch {
    // A browser that keeps nothing: Start is pressed again.
  }
  return false;
};

export function openHall(settings, { player, tracks, pieceOf, volume }) {
  const about = ({ track }) => tracks.find((t) => t.name === track);
  const pieces = new Map();
  /** Each track of the list is composed once and kept. */
  const piece = (request) => {
    const key = keyOf(request);
    if (!pieces.has(key)) {
      const { seconds, marks, labels, movements, pictures } = pieceOf(request);
      pieces.set(key, { seconds, marks, labels, movements, scenes: pictures.map((p) => pieceFrom(p)) });
    }
    return pieces.get(key);
  };
  const hall = $("hall");
  let drawn = "";
  const say = (id, text) => $(id).textContent !== text && ($(id).textContent = text);

  function draw(show) {
    const { state, request, waits } = show;
    const track = about(request);
    hall.classList.toggle("dark", state === "closed");
    hall.classList.toggle("title", state === "title");
    const second = show.second;
    const { label, movement, index } = wordsAt(piece(request), second);
    // Genesis is rendered as a whole: whoever waits for it is told so, on the wall and on the desk.
    const making = waits === null ? "" : `This piece is being made here first: ${Math.floor(100 * waits)} %.`;
    say("hall-title", track.title);
    say("hall-line", state === "title" ? track.when : label);
    // What will be heard, before it is heard: nobody meets a heartbeat unprepared.
    say("hall-note", state === "title" ? [track.card, making].filter(Boolean).join(" ") : "");
    const key = `${keyOf(request)} ${index}`;
    if (key !== drawn) {
      drawn = key;
      $("hall-scene").piece = piece(request).scenes[index];
    }
    draw.from = movement.start_s;
    const { x, y } = drift(performance.now() / 1000);
    hall.style.setProperty("--x", x.toFixed(4));
    hall.style.setProperty("--y", y.toFixed(4));
    const quiet = settings.from === null ? "" : ` It is dark and quiet outside ${settings.said}.`;
    const sound = !show.sound ? "Without sound, until Start is pressed." : show.lost ? "The sound is lost and is being asked for again." : making ? `The sound begins soon. ${making}` : "With sound.";
    say("hall-state", `${state === "closed" ? "Closed now." : sound}${quiet}`);
  }

  const words = (minutes) => `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
  settings.said = settings.from === null ? "" : `${words(settings.from)} to ${words(settings.to)}`;
  const titleFor = (request) => (about(request).before ? CARE_S : TITLE_S);
  const show = new Show({ ...settings, player, now: Date.now, lengthOf: (request) => piece(request).seconds, titleFor, changed: draw });
  const before = player.loud;
  const level = settings.pressed ? volume() : settings.volume;
  player.volume = level;
  $("hall-volume").set(level, { quiet: true });

  const address = addressFor(settings.link, location);
  $("hall-address").hidden = !address;
  if (address) {
    say("hall-url", address.replace(/^https?:\/\//, "").replace(/\/$/, ""));
    try {
      const { path, size } = qrPath(address);
      $("hall-code").setAttribute("viewBox", `0 0 ${size} ${size}`);
      $("hall-code").lastElementChild.setAttribute("d", path);
    } catch {
      $("hall-code").setAttribute("hidden", ""); // too long for a code: the address alone
    }
  }

  $("album").hidden = true;
  $("album").inert = true;
  hall.hidden = false;
  $("hall-leave").hidden = !settings.pressed;
  $("hall-scene").clock = { get currentTime() { return Math.max(0, show.second - draw.from); }, paused: false };

  // The desk and the pointer.
  let alone;
  const wake = () => {
    hall.classList.remove("alone");
    clearTimeout(alone);
    alone = setTimeout(() => hall.classList.add("alone"), 1000 * DESK_S);
  };
  let held;
  const ears = new AbortController();
  const on = (type, does, target = window) => target.addEventListener(type, does, { signal: ears.signal });
  on("keydown", (event) => {
    if (event.key === "Escape" && settings.pressed && !document.fullscreenElement) return leave();
    wake();
  });
  // Until the sound is on, a touch or a move of the mouse is enough; afterwards visitors who touch the screen change nothing.
  on("pointermove", () => !show.sound && wake());
  on("pointerdown", (event) => {
    if (!show.sound || !hall.classList.contains("alone")) return wake();
    event.preventDefault();
    held = setTimeout(wake, HOLD);
  });
  for (const type of ["pointerup", "pointercancel"]) on(type, () => clearTimeout(held));
  on("contextmenu", (event) => event.preventDefault());

  // The screen stays on; the lock is lost with every hidden page and asked for again.
  let lock;
  const light = async () => {
    try {
      if (!lock || lock.released) lock = await navigator.wakeLock?.request("screen");
    } catch {
      // The machine's own settings have to do it: docs/installation.md.
    }
  };
  on("visibilitychange", () => document.visibilityState === "visible" && light(), document);
  // A fault that nobody caught: the page is opened again, and goes on by itself.
  let fault;
  const broken = () => settings.pressed || (fault ??= setTimeout(() => location.reload(), 30_000));
  on("error", broken);
  on("unhandledrejection", broken);

  const start = () => {
    player.unlock();
    show.start();
    memory(true);
    draw(show);
  };
  on("click", start, $("hall-start"));
  on("click", () => (memory(false), show.mute()), $("hall-mute"));
  on("click", () => leave(), $("hall-leave"));
  on("input", () => (player.volume = $("hall-volume").value), $("hall-volume"));

  function leave() {
    ears.abort();
    clearInterval(beat);
    clearTimeout(alone);
    clearTimeout(held);
    lock?.release().catch(() => {});
    player.stop();
    player.volume = before;
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    hall.hidden = true;
    $("hall-scene").piece = null;
    $("album").hidden = $("album").inert = false;
    $("hall-key").querySelector("button").focus();
  }

  const beat = setInterval(() => {
    show.tick();
    draw(show);
  }, 250);
  show.tick();
  if (settings.pressed) {
    hall.requestFullscreen?.().catch(() => {});
    start();
  } else if (memory()) show.start();
  draw(show);
  light();
  wake();
  return show;
}
