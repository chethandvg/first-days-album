// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The page: the tracks, the player, the picture in step with the sound, and where every note comes from.

import { announce, setMotion, setTheme } from "@chethandvg/design-system";
import { pieceFrom } from "@chethandvg/visuals-core";
import "@chethandvg/visuals-core/player.js";
import { openHall } from "./hall.js";
import { clock, ledgerOf, notesAt, tell, wordsAt } from "./notes.js";
import { Player } from "./player.js";
import { keyOf } from "./shelf.js";
import { beginningWith, settingsFrom } from "./show.js";
import init, * as album from "./wasm/first_days_album_wasm.js";

const $ = (id) => document.getElementById(id);
const make = (tag, props = {}, ...children) => {
  const element = Object.assign(document.createElement(tag), props);
  element.append(...children);
  return element;
};

await init();
const tracks = album.tracks();
const player = new Player(0.3);
const about = (name) => tracks.find((t) => t.name === name);

/** What is chosen: the request, its summary, its notes, its pictures and, but for Genesis, its manifest. */
let chosen;
/** The movement whose picture is shown. */
let shown = -1;
/** Where Play begins when nothing is playing. */
let begin = 0;
let place;

/** Whether the player has what is chosen here. */
const ours = () => player.state !== "idle" && player.request && keyOf(player.request) === keyOf(chosen.request);
const position = () => (ours() ? player.position : begin);

/** The track that the address names, or null. A wrong one says why and is left alone. */
function fromAddress() {
  const said = new URLSearchParams(location.hash.slice(1));
  if (!said.has("track")) return null;
  const request = { track: said.get("track"), version: Number(said.get("version") ?? 1) };
  try {
    return album.compose(request).request;
  } catch (error) {
    problem(`The address of this page asks for something that is not there: ${error.message}`);
    return null;
  }
}

function problem(text) {
  $("problem").textContent = text;
  $("problem").hidden = !text;
}

/** A piece with all that is shown of it. */
function pieceOf(request) {
  const piece = album.compose(request);
  return { ...piece, version: request.version ?? 1, events: album.events(request), pictures: album.pictures(request) };
}

/** Shows a track; what is playing goes over to it. */
function choose(request) {
  const was = player.state;
  const track = about(request.track);
  chosen = pieceOf(request);
  chosen.manifest = request.track === "genesis" ? null : album.manifest(request);
  begin = 0;
  shown = -1;
  document.title = `${track.title} · First days album`;
  $("title").textContent = track.title;
  $("when").textContent = `Track ${track.number} · ${track.when}`;
  $("before").textContent = track.before ?? "";
  $("before").hidden = !track.before;
  $("about").textContent = track.about;
  $("words").textContent = chosen.words;
  $("notes").replaceChildren();
  $("manifest").open = false;
  document.querySelector(`input[name="track"][value="${track.name}"]`).checked = true;
  $("versions-box").hidden = track.versions.length < 2;
  $("versions").replaceChildren(
    ...track.versions.map((v) => {
      const button = make("button", { type: "button", onclick: () => choose({ track: track.name, version: v.number }) }, make("strong", { textContent: `${v.number}. ${v.name}` }), make("span", { textContent: v.about }));
      button.setAttribute("aria-pressed", String(v.number === chosen.version));
      return button;
    }),
  );
  showPlace();
  history.replaceState(null, "", `#${new URLSearchParams({ track: track.name, version: chosen.version })}`);
  if (["playing", "waiting"].includes(was)) play();
  else if (was !== "idle") player.stop();
  // Tracks 2 and 3 are made in the background at once; Genesis, which needs a gigabyte, only when it is wanted.
  if (request.track !== "genesis") player.prepare(chosen.request);
  showState();
  follow();
}

/** The slider for the place, new for every track, since each has its own length. */
function showPlace() {
  place = document.createElement("dj-knob");
  for (const [name, value] of Object.entries({ label: "Place", min: 0, max: Math.floor(chosen.seconds), step: 5, fine: 1, big: 30, default: 0, value: 0 })) place.setAttribute(name, value);
  place.format = (value) => `${clock(value)} of ${clock(chosen.seconds)}`;
  place.homing = false;
  place.heft = false;
  let resting;
  place.addEventListener("input", () => {
    // The place follows the hand; the sound goes there once the hand rests.
    clearTimeout(resting);
    place.busy = true;
    resting = setTimeout(() => {
      place.busy = false;
      seek(place.value);
    }, 250);
  });
  $("place").replaceChildren(place);
}

function seek(second) {
  if (["playing", "waiting", "paused"].includes(player.state) && ours()) player.seek(second);
  else {
    if (player.state === "over") player.stop();
    begin = second;
    follow();
  }
}

function play() {
  problem("");
  player.play(chosen.request, chosen.seconds, begin);
  begin = 0;
}
const press = () => (["playing", "waiting"].includes(player.state) ? player.pause() : player.state === "paused" && ours() ? player.resume() : play());

/** The button, the progress and what is said to a screen reader. */
function showState() {
  const { state } = player;
  const label = ["playing", "waiting"].includes(state) ? "Pause" : state === "paused" ? "Go on" : "Play";
  const face = $("play").querySelector(".dj-cap");
  if (face.textContent !== label) face.textContent = label;
  const share = player.made.get(keyOf(chosen.request)) ?? 0;
  const genesis = chosen.request.track === "genesis";
  $("making").hidden = !(genesis ? player.genesis : state === "waiting");
  $("making-text").textContent = genesis ? "Genesis is rendered as a whole on your device, once. That takes half a minute, and longer on a phone." : "The first seconds are being made.";
  $("making-bar").value = share;
  if (place && !place.busy) place.set(position(), { quiet: true });
}

/** Keeps the words and the picture with the music. */
function follow() {
  const at = position();
  const { mark, index } = wordsAt(chosen, at);
  if ($("now").textContent !== mark.text) $("now").textContent = mark.text;
  if (index !== shown) {
    shown = index;
    $("scene").piece = pieceFrom(chosen.pictures[index]);
    $("seen").textContent = `The picture: ${chosen.movements[index].reading}`;
  }
}

/** The notes of this moment; `side` is the height at which the picture was pressed, from 0 to 1. */
function ask(side) {
  const at = position();
  const notes = notesAt(chosen.events, at, { side });
  const layers = new Map(chosen.manifest?.layers.map((l) => [l.id, l]));
  $("notes").replaceChildren(
    make("li", { className: "soft", textContent: notes.length ? `At ${clock(notes.length === 1 ? notes[0].t : at)}:` : "No note has sounded yet." }),
    ...notes.map((e) => {
      const { title, text, reason } = tell(e, layers.get(e.part));
      const li = make("li", {}, make("strong", { textContent: title }), make("small", { textContent: text }));
      if (reason) li.append(make("small", { className: "soft", textContent: `For musicians: ${reason}` }));
      const ledger = ledgerOf(e.claim);
      if (ledger) li.append(make("small", {}, "The source: ", make("a", { href: ledger, textContent: e.claim, rel: "noreferrer" })));
      return li;
    }),
  );
  announce(notes.length ? `${notes.length} notes at ${clock(at)}` : "No note sounds now");
}

/** Hands a file to the person. */
function save(name, type, data) {
  const link = make("a", { href: URL.createObjectURL(new Blob([data], { type })), download: name });
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

function showManifest() {
  if (!$("manifest").open) return;
  const { request, slug } = chosen;
  const genesis = request.track === "genesis";
  const manifest = genesis ? player.manifest : chosen.manifest;
  const layers = manifest?.layers ?? [];
  $("layers").replaceChildren(
    ...layers.flatMap((l) => [make("dt", { textContent: `${l.name} (${l.kind === "composed" ? "composed" : "from the data"})` }), make("dd", { textContent: l.legend ?? `From the claim ${l.claim}.` })]),
    ...(layers.length ? [] : [make("dt", { textContent: "Not there yet" }), make("dd", { textContent: "The manifest of Genesis comes with its sound. Press Play once." })]),
  );
  const file = (label, name, type, data) => make("button", { type: "button", textContent: label, onclick: () => save(name, type, data()) });
  $("files").replaceChildren(
    ...(manifest ? [file("Manifest (JSON)", `${slug}.manifest.json`, "application/json", () => JSON.stringify(manifest, null, 2))] : []),
    ...(genesis ? [] : [file("Score (JSON)", `${slug}.score.json`, "application/json", () => JSON.stringify(album.score(request), null, 2)), file("MIDI", `${slug}.mid`, "audio/midi", () => album.midi(request))]),
    file("Captions (WebVTT)", `${slug}.vtt`, "text/vtt", () => album.captions(request)),
  );
}

$("tracks").append(
  ...tracks.map((t) =>
    make("label", {}, make("input", { type: "radio", name: "track", value: t.name, onchange: () => choose({ track: t.name, version: 1 }) }), make("strong", { textContent: `${t.number}. ${t.title}` }), make("span", { textContent: t.when })),
  ),
);
$("volume").format = $("hall-volume").format = (value) => `${Math.round(100 * value)} %`;
$("volume").sync();
$("volume").addEventListener("input", () => (player.volume = $("volume").value));
$("play").addEventListener("click", press);
$("stop").addEventListener("click", () => {
  begin = 0;
  player.stop();
});
$("ask").addEventListener("click", () => ask());
$("scene").addEventListener("click", (event) => {
  const box = $("scene").getBoundingClientRect();
  ask(1 - (event.clientY - box.top) / box.height);
});
$("scene").clock = {
  get currentTime() {
    return Math.max(0, position() - (chosen?.movements[shown]?.start_s ?? 0));
  },
  get paused() {
    return player.state !== "playing";
  },
};
$("manifest").addEventListener("toggle", showManifest);
$("look").addEventListener("input", () => {
  const light = $("look").value === "light";
  setTheme(light ? "putty" : "graphite");
  $("scene").setAttribute("theme", light ? "light" : "dark");
});
$("motion").addEventListener("input", () => {
  const less = $("motion").value === "reduced";
  setMotion(less || matchMedia("(prefers-reduced-motion: reduce)").matches);
  $("scene").setAttribute("motion", $("motion").value);
});
addEventListener("keydown", (event) => {
  if (!$("hall").hidden || event.altKey || event.ctrlKey || event.metaKey || event.target.closest?.("input, button, a, summary, textarea, [role=radio]")) return;
  const way = { ArrowLeft: -5, ArrowRight: 5 }[event.key];
  if (event.key === " ") press();
  else if (way) seek(Math.max(0, Math.min(chosen.seconds - 1, position() + way)));
  else return;
  event.preventDefault();
});
player.addEventListener("change", () => {
  showState();
  if (player.state === "playing") problem("");
  if ($("hall").hidden && player.state !== "idle") announce({ waiting: "One moment", playing: `${about(chosen.request.track).title} is playing`, paused: "Paused", over: "The track is over" }[player.state]);
  follow();
});
player.addEventListener("making", ({ detail }) => {
  showState();
  // The manifest of Genesis comes with its sound. Else nothing in the list changes, and who has the focus in it keeps it.
  if (chosen.request.track === "genesis" && detail.share === 1 && detail.key === keyOf(chosen.request)) showManifest();
});
player.addEventListener("time", () => {
  showState();
  follow();
});
player.addEventListener("problem", ({ detail }) => problem(detail));
addEventListener("hashchange", () => {
  const next = fromAddress();
  if (next) choose(next);
});

const settings = settingsFrom(location.search, tracks);
if (settings.problems.length) problem(`The address of this page: ${settings.problems.join("; ")}.`);
const hall = (options) => openHall(options, { player, tracks, pieceOf, volume: () => $("volume").value });
$("hall-key").addEventListener("click", async () => {
  await player.stop();
  // The loop begins with the track that is chosen here. The version that is chosen here is heard there too, unless the address
  // names the tracks and their versions itself.
  const { request, version } = chosen;
  const list = settings.named ? settings.list : settings.list.map((r) => (r.track === request.track ? { track: r.track, version } : r));
  hall({ ...settings, list: beginningWith(list, { track: request.track, version }), pressed: true });
});

// Track 2 stands ready first: it plays at once, while Genesis has to be rendered.
choose(fromAddress() ?? { track: "clock", version: 1 });
if (settings.installation) hall({ ...settings, pressed: false });
document.body.dataset.ready = "yes";
// For the tests, and for whoever wants to look inside from the console.
Object.assign(globalThis, { firstDays: { player, album } });

if ("serviceWorker" in navigator) {
  navigator.serviceWorker
    .register("sw.js")
    .then(() => navigator.serviceWorker.ready)
    .then(() => ($("offline").textContent = "This page is kept on your device now and also opens without a network."))
    .catch(() => ($("offline").textContent = "This browser does not keep the page; it needs the network to open, and then no more."));
}
