// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// page.js and hall.js with the real album, against a stand-in for the browser: what is said and asked for after each press. How it
// looks and sounds is for test/browser.

import assert from "node:assert/strict";
import { register } from "node:module";
import { test } from "node:test";
import { open } from "./stand-in/document.mjs";

register("./stand-in/hooks.mjs", import.meta.url);
const { elements: $, workers, faults, key } = open("https://example.org/album/?tracks=2.3,3&volume=2#track=clock&version=2");
await import("../page.js");
const { player } = globalThis.firstDays;
const rest = (ms) => new Promise((done) => setTimeout(done, ms));
/** The audio thread says how many seconds it has played. */
const heard = (seconds) => player.told({ id: player.id, played: 44_100 * seconds, at: 0 });
const face = () => $.play.querySelector(".dj-cap").textContent;

test("the address chooses the track, and what is wrong in it is said", () => {
  assert.match(document.title, /^Thirty-nine/);
  assert.equal(document.body.dataset.ready, "yes");
  assert.match($.problem.textContent, /volume=2 is not between 0 and 1/);
  assert.match($.now.textContent, /back of the head/);
  assert.equal($.before.hidden, true);
  assert.equal($.versions.children[1].attributes["aria-pressed"], "true");
  assert.deepEqual(workers[0].sent, [{ make: { track: "clock", version: 2 } }]);
});

test("Play, the words and the picture that follow, a note and its source", async () => {
  $.play.press();
  await rest(50);
  assert.equal(player.state, "waiting");
  assert.equal($.making.hidden, false);
  assert.equal($.problem.hidden, true);
  heard(75);
  assert.deepEqual([player.state, face(), $.making.hidden], ["playing", "Pause", true]);
  assert.match($.now.textContent, /13 to 24: the chest/);
  assert.match($.seen.textContent, /Twelve segments/);
  assert.equal($.scene.piece.scene.id ?? "rain", "rain");
  $.scene.press({ clientY: 60 });
  assert.match($.notes.textContent, /^At 1:15:.* Hz · /);
  $.ask.press();
  assert.match($.notes.textContent, /The source: +(album|bio):/);
  assert.match($.notes.textContent, /· the new segment +Segment 13 of 39, number 1 of the chest/);
  assert.doesNotMatch($.notes.textContent, /E\(/);
  $.manifest.open = true;
  $.manifest.dispatchEvent(new Event("toggle"));
  assert.match($.layers.textContent, /the new segment \(from the data\)/);
  assert.equal($.files.children.length, 4);
});

test("another track and version go on playing, and the care note is there", async () => {
  $.tracks.children[2].children[0].onchange();
  await rest(320);
  assert.deepEqual(player.request, { track: "heartbeat", version: 1 });
  assert.equal($.before.hidden, false);
  assert.match($.before.textContent, /track 2 has none/);
  $.versions.children[2].press();
  await rest(320);
  assert.deepEqual(player.request, { track: "heartbeat", version: 3 });
  assert.equal(location.hash, "#track=heartbeat&version=3");
});

test("a manifest that is there already is not built anew when its track is finished", async () => {
  $.manifest.open = true;
  $.manifest.dispatchEvent(new Event("toggle"));
  const files = [...$.files.children];
  assert.equal(files.length, 4);
  player.progress("heartbeat-3", 1);
  assert.ok($.files.children.every((button, i) => button === files[i]));
  $.manifest.open = false;
});

test("Genesis is asked for in a worker of its own, and one sees how far it is", async () => {
  $.tracks.children[0].children[0].onchange();
  await rest(320);
  workers[0].onmessage({ data: { waits: { track: "genesis", version: 1 }, key: "genesis-1" } });
  await rest(600);
  assert.equal(workers[1].name, "genesis.js");
  assert.equal($.making.hidden, false);
  assert.ok($["making-bar"].value > 0 && $["making-bar"].value < 0.1);
  $.manifest.open = true;
  $.manifest.dispatchEvent(new Event("toggle"));
  assert.match($.layers.textContent, /comes with its sound/);
  // While it is being made nothing in the open manifest is built anew: whoever stands on a button there stays on it.
  const files = [...$.files.children];
  const before = $["making-bar"].value;
  await rest(1100);
  assert.ok($["making-bar"].value > before);
  assert.ok(files.length && $.files.children.every((button, i) => button === files[i]));
  workers[1].onmessage({ data: { problem: "out of memory" } });
  assert.match($.problem.textContent, /1.1 GB/);
  assert.equal(face(), "Play");
});

test("keys, light and motion", async () => {
  key(" ");
  await rest(50);
  assert.equal(player.state, "waiting");
  key(" ");
  await rest(350);
  assert.equal(face(), "Go on");
  for (const [id, value] of [["look", "light"], ["motion", "reduced"]]) {
    $[id].value = value;
    $[id].dispatchEvent(new Event("input"));
  }
  assert.deepEqual([globalThis.theme, globalThis.motion, $.scene.attributes], ["putty", true, { theme: "light", motion: "reduced" }]);
});

test("the full screen: it begins with sound, can be silent, and leaves the page as it was", async () => {
  $["hall-key"].press();
  await rest(700);
  assert.deepEqual([$.hall.hidden, $.album.hidden, $["hall-leave"].hidden], [false, true, false]);
  assert.ok($.hall.classList.contains("title"));
  assert.deepEqual([$["hall-title"].textContent, $["hall-line"].textContent], ["Thirty-nine", "From about week 3 after fertilisation"]);
  assert.match($["hall-note"].textContent, /count with it\.$/);
  assert.equal($["hall-url"].textContent, "example.org/album");
  assert.match($["hall-code"].lastElementChild.attributes.d, /^M4 4h1v1h-1z/);
  assert.match($["hall-state"].textContent, /^With sound/);
  assert.deepEqual(workers[0].sent.findLast((m) => m.make), { make: { track: "clock", version: 3 } });
  $["hall-mute"].press();
  assert.match($["hall-state"].textContent, /^Without sound/);
  $["hall-leave"].press();
  assert.deepEqual([$.hall.hidden, $.album.hidden], [true, false]);
  await rest(50);
  assert.deepEqual(faults, []);
});

test("the full screen begins with the track that is chosen, and says before a heartbeat that one comes", async () => {
  $.tracks.children[2].children[0].onchange();
  $["hall-key"].press();
  await rest(50);
  assert.deepEqual([$["hall-title"].textContent, $["hall-line"].textContent], ["First heartbeat", "Weeks 6 to 10 of gestation"]);
  assert.match($["hall-note"].textContent, /You will hear the heartbeat of human embryos, made by a computer\./);
  $["hall-leave"].press();
  // The address names version 3 of the clock: another version that is chosen on the page does not take its place.
  $.tracks.children[1].children[0].onchange();
  $.versions.children[1].press();
  $["hall-key"].press();
  await rest(50);
  assert.deepEqual(workers[0].sent.findLast((m) => m.make), { make: { track: "clock", version: 3 } });
  $["hall-leave"].press();
  await rest(50);
  assert.deepEqual(faults, []);
});

test("where Genesis comes first the wall and the desk say how far it is", async () => {
  const { openHall } = await import("../hall.js");
  const { album } = globalThis.firstDays;
  const pieceOf = (request) => ({ ...album.compose(request), pictures: album.pictures(request) });
  const show = openHall({ list: [{ track: "genesis", version: 1 }], from: null, to: null, volume: 1, link: "none", pressed: true }, { player, tracks: album.tracks(), pieceOf, volume: () => 0.3 });
  player.progress("genesis-1", 0.4);
  await rest(300);
  assert.equal(show.state, "title");
  assert.deepEqual(["genesis", "clock", "heartbeat"].map((track) => show.titleFor({ track })), [16, 8, 16]);
  assert.match($["hall-note"].textContent, /heartbeat of human embryos, made by a computer\. This piece is being made here first: 40 %\.$/);
  assert.match($["hall-state"].textContent, /^The sound begins soon\. This piece is being made here first: 40 %\./);
  $["hall-leave"].press();
  await rest(50);
  assert.deepEqual(faults, []);
});

test("after a fault in the audio thread the full screen opens, and it can be left", async () => {
  if (!player.node) player.unlock();
  await rest(50);
  player.node.onprocessorerror();
  $["hall-key"].press();
  await rest(700);
  assert.deepEqual([$.hall.hidden, $.album.hidden], [false, true]);
  // And if the fault comes while it is open.
  player.node.onprocessorerror();
  $["hall-leave"].press();
  assert.deepEqual([$.hall.hidden, $.album.hidden], [true, false]);
  await rest(50);
  assert.deepEqual(faults, []);
});
