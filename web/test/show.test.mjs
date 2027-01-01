// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The installation against a clock that runs through weeks in seconds, and a player that can lose its sound.

import assert from "node:assert/strict";
import { test } from "node:test";
import { keyOf } from "../shelf.js";
import { AGAIN_S, CARE_S, LOST_S, SLEPT_S, Show, TITLE_S, beginningWith, drift, isOpen, minutesOf, settingsFrom } from "../show.js";

const TRACKS = [
  { name: "genesis", number: 1, versions: [{ number: 1 }] },
  { name: "clock", number: 2, versions: [{ number: 1 }, { number: 2 }, { number: 3 }] },
  { name: "heartbeat", number: 3, versions: [{ number: 1 }, { number: 2 }, { number: 3 }] },
];
const LENGTHS = { genesis: 308, clock: 273.7, heartbeat: 262.3 };
const LIST = settingsFrom("?tracks=1,2,3", TRACKS).list;

/** A room: a clock that the test moves, and a player that plays by it unless its device is gone. */
function room(options = {}) {
  let now = options.at ?? new Date(2027, 0, 11, 8, 0).getTime();
  const log = [];
  const player = {
    state: "idle", request: null, made: new Map(), failed: new Set(), device: true, blocked: false, closed: 0,
    play(request, seconds, at = 0) {
      log.push(`${keyOf(request)}${at ? `@${Math.round(at)}` : ""}`);
      Object.assign(this, { request, seconds, from: at, since: now, state: this.device ? "playing" : "waiting" });
    },
    prepare(request) {
      if (!this.blocked) this.made.set(keyOf(request), 1);
    },
    stop() {
      this.state = "idle";
    },
    close() {
      this.closed += 1;
    },
    get position() {
      if (this.state !== "playing") return this.from ?? 0;
      if (!this.device) return this.froze;
      const at = this.from + (now - this.since) / 1000;
      if (at >= this.seconds) this.state = "over";
      return Math.min(at, this.seconds);
    },
    lose() {
      this.froze = this.position;
      this.device = false;
    },
  };
  const show = new Show({ list: LIST, lengthOf: ({ track }) => LENGTHS[track], player, now: () => now, ...options });
  /** Lets so many seconds pass. */
  const pass = (seconds, step = 0.25) => {
    for (let t = 0; t < seconds; t += step) {
      now += 1000 * step;
      show.tick();
    }
  };
  const jump = (seconds) => {
    now += 1000 * seconds;
    show.tick();
  };
  show.tick();
  return { show, player, log, pass, jump, now: () => now };
}
const ROUND = LENGTHS.genesis + LENGTHS.clock + LENGTHS.heartbeat + 3 * TITLE_S;

test("without Start the pictures run through the album and no sound is asked for", () => {
  const { show, log, pass } = room();
  assert.equal(show.state, "title");
  pass(TITLE_S + 5);
  assert.deepEqual([show.state, show.request.track], ["playing", "genesis"]);
  assert.ok(Math.abs(show.second - 5) < 0.5);
  pass(LENGTHS.genesis);
  assert.equal(show.request.track, "clock");
  assert.deepEqual(log, []);
});

test("after Start it plays the album in a loop for a month, and nothing grows", () => {
  const { show, player, log, pass } = room({ from: 9 * 60, to: 18 * 60 });
  assert.equal(show.state, "closed");
  show.start();
  pass(3600 + ROUND + 10);
  assert.equal(show.state, "playing");
  // All that the installation and its player hold, as text: a list that grows with every tick, or a map, would be seen in it.
  const { log: _, ...rest } = player;
  const size = () => JSON.stringify([{ ...show, player: null }, { ...rest, ...player }], (key, value) => (value instanceof Map || value instanceof Set ? [...value] : value)).length;
  const [first, before] = [log.length, size()];
  assert.ok(first > LIST.length);
  pass(30 * 86_400, 1);
  // Nine hours a day; a day has about 37 rounds of the album.
  const rounds = (log.length - first) / LIST.length;
  assert.ok(Math.abs(rounds - (30 * 9 * 3600) / (ROUND + 3)) < 40, `${rounds} rounds`);
  assert.ok(Math.abs(size() - before) < 100, `${before} letters after the first round, ${size()} at the end`);
  for (let i = 1; i < log.length; i += 1) assert.equal(log[i], keyOf(LIST[(LIST.findIndex((r) => keyOf(r) === log[i - 1]) + 1) % 3]), `track ${i}`);
  assert.equal(player.closed, 0);
});

test("it is quiet and dark outside its hours, also over midnight", () => {
  const { show, player, pass } = room({ from: 9 * 60, to: 18 * 60, at: new Date(2027, 0, 11, 17, 55).getTime() });
  show.start();
  pass(240);
  assert.equal(player.state, "playing");
  pass(120);
  assert.deepEqual([show.state, player.state, show.second], ["closed", "idle", 0]);
  pass(15 * 3600 - 300, 1);
  assert.equal(show.state, "closed");
  pass(300, 1);
  assert.equal(show.state, "playing");
  for (const [minute, open] of [[539, false], [540, true], [1079, true], [1080, false]]) assert.equal(isOpen(minute, 540, 1080), open);
  for (const [minute, open] of [[0, true], [119, true], [120, false], [1199, false], [1200, true]]) assert.equal(isOpen(minute, 1200, 120), open);
  assert.ok(isOpen(5, null, 60) && isOpen(5, 60, 60));
});

test("after a sleep of the machine the track begins again", () => {
  const { show, log, pass, jump } = room();
  show.start();
  pass(TITLE_S + 100);
  jump(7 * 3600);
  assert.deepEqual([show.state, show.request.track], ["title", "genesis"]);
  pass(TITLE_S + 1);
  assert.deepEqual(log, ["genesis-1", "genesis-1"]);
  // A second or two without a tick is no sleep.
  jump(SLEPT_S - 5);
  assert.equal(show.state, "playing");
});

test("where the sound is lost the picture goes on, and the sound is taken up at its place", () => {
  const { show, player, log, pass } = room();
  show.start();
  pass(TITLE_S + 20);
  player.lose();
  pass(LOST_S + 1);
  assert.equal(show.lost, 1);
  assert.equal(player.closed, 1);
  const at = show.second;
  pass(25);
  assert.ok(Math.abs(show.second - at - 25) < 0.6, "the picture goes on");
  player.device = true;
  pass(AGAIN_S);
  assert.equal(show.lost, 0);
  assert.equal(player.state, "playing");
  assert.match(log.at(-1), /^genesis-1@\d+$/);
  assert.ok(Math.abs(show.second - at - 25 - AGAIN_S) < 1.5, `${show.second - at}`);
});

test("a device that never comes back stops neither the album nor the asking", () => {
  const { show, player, pass } = room();
  player.device = false;
  show.start();
  pass(2 * ROUND, 0.5);
  assert.equal(show.sound, true);
  assert.ok(player.closed > 20);
  assert.ok(["title", "playing"].includes(show.state));
});

test("the title waits for Genesis while it is rendered, and not for ever", () => {
  const { show, player, log, pass } = room();
  player.blocked = true;
  show.start();
  pass(20);
  player.made.set("genesis-1", 0.6); // how far it is
  pass(20);
  assert.equal(show.state, "title");
  player.made.set("genesis-1", 1);
  pass(1);
  assert.deepEqual([show.state, log], ["playing", ["genesis-1"]]);
  const other = room();
  other.player.blocked = true;
  other.show.start();
  other.pass(200);
  assert.equal(other.show.state, "playing");
});

test("while Genesis is made it is said how far it is, and a loop that nobody has ordered begins with a track that is there", () => {
  const { show, player, pass } = room({ list: settingsFrom("", TRACKS).list });
  player.blocked = true;
  player.made.set("clock-1", 0.05);
  show.start();
  assert.equal(show.request.track, "clock");
  assert.equal(show.waits, null);
  pass(TITLE_S + 1);
  assert.deepEqual([show.state, player.state], ["playing", "playing"]);
  const other = room();
  other.player.blocked = true;
  assert.equal(other.show.waits, null); // without sound nothing is waited for
  other.show.start();
  assert.equal(other.show.waits, 0);
  other.player.made.set("genesis-1", 0.4);
  assert.equal(other.show.waits, 0.4);
  other.player.made.set("genesis-1", 1);
  assert.equal(other.show.waits, null);
});

test("a title that has something to say before a heartbeat stands long enough to be read", () => {
  const { show, pass } = room({ titleFor: ({ track }) => (track === "clock" ? TITLE_S : CARE_S) });
  show.start();
  pass(CARE_S - 1);
  assert.equal(show.state, "title");
  pass(1.5);
  assert.equal(show.state, "playing");
  pass(LENGTHS.genesis + TITLE_S + 1);
  assert.deepEqual([show.state, show.request.track], ["playing", "clock"]);
});

test("the loop can begin with any of its tracks and stays the same loop", () => {
  const list = settingsFrom("?tracks=1,2.1,2.3,3", TRACKS).list;
  const keys = (request) => beginningWith(list, request).map(keyOf).join(" ");
  assert.equal(keys({ track: "clock", version: 3 }), "clock-3 heartbeat-1 genesis-1 clock-1");
  assert.equal(keys({ track: "clock", version: 2 }), "clock-1 clock-3 heartbeat-1 genesis-1");
  assert.equal(keys({ track: "heartbeat", version: 1 }), "heartbeat-1 genesis-1 clock-1 clock-3");
  const two = settingsFrom("?tracks=2.1,2.3", TRACKS).list;
  assert.deepEqual(beginningWith(two, { track: "genesis", version: 1 }), two);
});

test("a track that this machine cannot make is passed over", () => {
  const { show, player, log, pass } = room();
  player.blocked = true;
  show.start();
  pass(20);
  player.failed.add("genesis-1");
  player.blocked = false;
  pass(2 * ROUND);
  assert.ok(log.length >= 4 && log.every((key) => key !== "genesis-1"), log.join());
  // Without sound its picture is shown all the same.
  show.mute();
  pass(ROUND);
  assert.ok(show.index >= 0);
  // Where nothing can be made the pictures go on.
  const other = room({ list: [LIST[0]] });
  other.player.device = false;
  other.player.failed.add("genesis-1");
  other.player.blocked = true;
  other.show.start();
  other.pass(200);
  assert.equal(other.show.state, "playing");
});

test("the sound can be switched off, and the picture stays where it is", () => {
  const { show, player, pass } = room();
  show.start();
  pass(TITLE_S + 50);
  show.mute();
  assert.equal(player.state, "idle");
  pass(10);
  assert.ok(Math.abs(show.second - 60) < 1);
  assert.equal(show.lost, 0);
});

test("the address says what is wanted, and what is not understood is said", () => {
  const read = (search) => settingsFrom(search, TRACKS);
  const all = read("?mode=installation&from=9&to=17:30&tracks=1,3.2,clock&volume=0.8&link=https://example.org/album");
  assert.deepEqual(all, {
    installation: true, from: 540, to: 1050, volume: 0.8, link: "https://example.org/album", problems: [], named: true,
    list: [{ track: "genesis", version: 1 }, { track: "heartbeat", version: 2 }, { track: "clock", version: 1 }],
  });
  const usual = beginningWith(LIST, { track: "clock", version: 1 });
  assert.deepEqual(read(""), { installation: false, from: null, to: null, volume: 1, link: null, problems: [], named: false, list: usual });
  const wrong = read(`?from=25&to=9&tracks=4,2.9&volume=3&link=javascript:alert(1)`);
  assert.equal(wrong.problems.length, 6);
  assert.deepEqual([wrong.list, wrong.named, wrong.volume, wrong.link], [usual, false, 1, null]);
  assert.equal(read(`?link=https://example.org/${"x".repeat(90)}`).problems.length, 1);
  assert.equal(read("?volume=").volume, 0);
  for (const [text, minutes] of [["9", 540], ["09:05", 545], ["21.45", 1305], ["24", 1440], ["24:01", null], ["9:60", null], ["", null], [null, null], ["nine", null]]) assert.equal(minutesOf(text), minutes);
});

test("nothing stands still for long, and it moves too slowly to be seen", () => {
  let most = 0;
  for (let t = 0; t < 7200; t += 60) {
    const [a, b, later] = [drift(t), drift(t + 0.25), drift(t + 240)];
    assert.ok(Math.hypot(a.x - b.x, a.y - b.y) < 0.006);
    most = Math.max(most, Math.hypot(a.x - later.x, a.y - later.y));
    assert.ok(Math.abs(a.x) <= 1 && Math.abs(a.y) <= 1);
  }
  assert.ok(most > 1.5);
});
