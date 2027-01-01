// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The album in a loop, for a museum or a festival: which track is on, when it is quiet, and how it comes back after a sleep, a
// lost loudspeaker or a fault. It knows nothing of the page and asks the time from `now`, so days of it run in a test in seconds.

import { LONGEST } from "./qr.js";
import { keyOf } from "./shelf.js";

/** Seconds for which the title of the next track stands, in silence. */
export const TITLE_S = 8;
/** The same for a track in which a heartbeat is heard: time to read that, and to walk on. */
export const CARE_S = 16;
/** The longest time, in seconds, for which a title waits until its track is made. */
export const WAIT_S = 180;
/** Seconds without a step forward after which the sound counts as lost. */
export const LOST_S = 10;
/** Seconds between two attempts to bring a lost sound back; the picture goes on meanwhile. */
export const AGAIN_S = 30;
/** A jump of the clock, in seconds, that only a sleep of the machine explains. */
export const SLEPT_S = 60;

/** The hour and minute of `9`, `9:30` or `21.45` in minutes, or null. */
export function minutesOf(text) {
  const [, h, m = "0"] = /^(\d{1,2})(?:[:.](\d{2}))?$/.exec(text?.trim() ?? "") ?? [];
  const minutes = 60 * Number(h) + Number(m);
  return h !== undefined && Number(m) < 60 && minutes <= 1440 ? minutes : null;
}

/** Whether it is open at a minute of the day: from one time to another, also over midnight; always, if a time is missing or both are the same. */
export function isOpen(minute, from, to) {
  if (from === null || to === null || from === to) return true;
  return from < to ? minute >= from && minute < to : minute >= from || minute < to;
}

/**
 * What an address asks for: `?mode=installation&from=9&to=18&tracks=1,3.2&volume=0.8`. A track may name its version after a dot.
 * `link` is the address for visitors, for the QR code; without it the page's own is meant, and `link=none` shows none.
 * What cannot be understood is said in `problems` and has its usual value. `named`: whether the address names tracks; without that
 * all are played, and the loop begins with the second one, which plays at once, while Genesis can be made meanwhile.
 * @param {string} search @param {{ name: string, number: number, versions: { number: number }[] }[]} tracks
 */
export function settingsFrom(search, tracks) {
  const said = new URLSearchParams(search);
  const problems = [];
  const time = (name) => {
    const text = said.get(name);
    const minutes = minutesOf(text);
    if (text !== null && minutes === null) problems.push(`${name}=${text} is no time of day, such as 9 or 17:30`);
    return minutes;
  };
  const list = [];
  for (const one of (said.get("tracks") ?? "").split(",").map((t) => t.trim()).filter(Boolean)) {
    const [name, version = "1"] = one.split(".");
    const track = tracks.find((t) => t.name === name || String(t.number) === name);
    if (track?.versions.some((v) => String(v.number) === version)) list.push({ track: track.name, version: Number(version) });
    else problems.push(`there is no track ${one}`);
  }
  const volume = said.has("volume") ? Number(said.get("volume")) : 1;
  if (!(volume >= 0 && volume <= 1)) problems.push(`volume=${said.get("volume")} is not between 0 and 1`);
  let link = said.get("link");
  if (link && link !== "none" && !(/^https?:\/\/[^\s"<>]+$/.test(link) && new TextEncoder().encode(link).length <= LONGEST)) {
    problems.push(`link=${link} is no web address of at most ${LONGEST} bytes`);
    link = null;
  }
  const [from, to] = [time("from"), time("to")];
  if ((from === null) !== (to === null)) problems.push("a quiet time needs both from and to");
  return {
    installation: said.get("mode") === "installation",
    from,
    to,
    named: list.length > 0,
    list: list.length ? list : [...tracks.slice(1), ...tracks.slice(0, 1)].map((t) => ({ track: t.name, version: 1 })),
    volume: volume >= 0 && volume <= 1 ? volume : 1,
    link,
    problems,
  };
}

/** The list with a track of it at the beginning: this very version, or else the first of the same track; the loop stays the same. */
export function beginningWith(list, request) {
  const exact = list.findIndex((r) => keyOf(r) === keyOf(request));
  const first = Math.max(0, exact < 0 ? list.findIndex((r) => r.track === request.track) : exact);
  return [...list.slice(first), ...list.slice(0, first)];
}

/** The address that visitors are shown, or null: one of this computer only helps nobody. */
export const addressFor = (link, here) => (link === "none" ? null : link ? link : /^(localhost|127\.|\[::1\])/.test(here.hostname) ? null : `${here.origin}${here.pathname}`);

/** Where still things stand at a second: they go round slowly, so that nothing burns into the screen. From -1 to 1 each way. */
export const drift = (second) => ({ x: Math.sin((2 * Math.PI * second) / 660), y: Math.sin((2 * Math.PI * second) / 420) });

export class Show {
  /**
   * @param {object} options
   * @param {{ track: string, version: number }[]} options.list
   * @param {(request: any) => number} options.lengthOf the seconds of a track
   * @param {(request: any) => number} [options.titleFor] the seconds for which its title stands
   * @param {any} options.player the Player, or something like it
   * @param {() => number} options.now milliseconds, as Date.now gives them
   * @param {number | null} [options.from] @param {number | null} [options.to] minutes of the day
   * @param {(show: Show) => void} [options.changed]
   */
  constructor({ list, lengthOf, titleFor = () => TITLE_S, player, now, from = null, to = null, changed = () => {} }) {
    Object.assign(this, { list, lengthOf, titleFor, player, now, from, to, changed });
    /** "closed", "title" or "playing" */
    this.state = "closed";
    this.index = -1;
    /** Whether somebody has pressed Start. Until then the pictures run without sound. */
    this.sound = false;
    this.last = now();
    this.since = this.last;
    this.heard = { at: 0, when: this.last };
    this.lost = 0;
  }

  get request() {
    return this.list[Math.max(0, this.index)];
  }

  /** The second of the track that is shown: that of the sound, or of our own clock where there is none. */
  get second() {
    if (this.state !== "playing") return 0;
    return this.sound && !this.lost && this.player.request && keyOf(this.player.request) === keyOf(this.request) ? this.player.position : this.offset + (this.now() - this.since) / 1000;
  }

  /** Somebody has pressed Start: from now on with sound, from the beginning of the track that is on. */
  start() {
    this.sound = true;
    this.lost = 0;
    if (this.state !== "closed") this.title(Math.max(0, this.index));
  }

  /** The sound off again; the pictures go on. */
  mute() {
    const second = this.second;
    this.sound = false;
    this.player.stop();
    this.offset = second;
    this.since = this.now();
    this.changed(this);
  }

  become(state) {
    this.state = state;
    this.since = this.now();
    this.offset = 0;
    this.heard = { at: 0, when: this.since };
    this.changed(this);
  }

  /** The title of a track, and quiet while it stands; the track is made ready meanwhile. */
  title(index) {
    this.index = index % this.list.length;
    // A track that this machine cannot make, for want of memory, is passed over.
    for (let k = 1; k < this.list.length && this.impossible; k += 1) this.index = (this.index + 1) % this.list.length;
    if (this.sound) {
      this.player.stop();
      this.player.prepare(this.request);
    }
    this.become("title");
  }

  open() {
    const time = new Date(this.now());
    return isOpen(60 * time.getHours() + time.getMinutes(), this.from, this.to);
  }

  /** How much of a track is made. */
  made(request) {
    return this.player.made.get(keyOf(request)) ?? 0;
  }

  /** The share that is made of a track whose title waits for it, or null where nothing is waited for. Genesis is rendered as a whole. */
  get waits() {
    const share = this.made(this.request);
    return this.state === "title" && this.sound && this.request.track === "genesis" && share < 1 ? share : null;
  }

  /** Whether there is sound to be played and this track cannot be made here. */
  get impossible() {
    return this.sound && this.player.failed.has(keyOf(this.request));
  }

  play() {
    if (this.sound) {
      this.player.play(this.request, this.lengthOf(this.request));
      this.player.prepare(this.list[(this.index + 1) % this.list.length]);
    }
    this.lost = 0;
    this.become("playing");
  }

  /** Looks what has to happen; call it a few times a second. */
  tick() {
    const now = this.now();
    const slept = now - this.last > 1000 * SLEPT_S || now < this.last - 1000;
    this.last = now;
    if (!this.open()) {
      if (this.state !== "closed") {
        if (this.sound) this.player.stop();
        this.become("closed");
      }
      return;
    }
    if (this.state === "closed") return this.title(this.index + 1);
    // After a sleep nobody knows where the sound is: the track begins again.
    if (slept) return this.title(this.index);
    if (this.state === "title") {
      const waited = (now - this.since) / 1000;
      if (this.impossible && this.list.some((r) => !this.player.failed.has(keyOf(r)))) return this.title(this.index + 1);
      // Genesis takes half a minute to make; the title stands so long.
      const ready = this.waits === null && this.made(this.request) >= 0.01;
      if (waited >= this.titleFor(this.request) && (!this.sound || ready || waited >= WAIT_S)) this.play();
      return;
    }
    if (this.second >= this.lengthOf(this.request) - 0.05 || (this.sound && !this.lost && this.player.state === "over")) return this.title(this.index + 1);
    if (this.sound) this.listen(now);
  }

  /**
   * Whether the sound goes on. While a track is being made it does not, and that is no fault. Where it is lost the picture goes on
   * by our own clock, and the sound is asked for again, until it is there.
   */
  listen(now) {
    const { player } = this;
    if (player.position > this.heard.at + 0.01 && player.state === "playing") {
      this.heard = { at: player.position, when: now };
      if (this.lost) {
        this.lost = 0;
        this.changed(this);
      }
      return;
    }
    const making = player.state === "waiting" && this.made(this.request) < 1;
    const patience = this.lost ? AGAIN_S : making ? WAIT_S : LOST_S;
    if (now - this.heard.when < 1000 * patience) return;
    if (!this.lost) {
      this.offset = player.position;
      this.since = now;
    }
    const at = this.second;
    this.lost += 1;
    this.heard = { at, when: now };
    // A new audio graph, at the second at which the picture is.
    player.close();
    player.play(this.request, this.lengthOf(this.request), at);
    this.changed(this);
  }
}
