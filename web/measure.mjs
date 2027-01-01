// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// How long each track takes to make in WebAssembly, and how much memory it needs: one after the other, each in a process of its
// own, in Node, whose engine is that of Chromium.
//
//   node measure.mjs

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import init, * as album from "../bindings/wasm/pkg/web/first_days_album_wasm.js";
import { estimate } from "./genesis.js";

const HERE = fileURLToPath(import.meta.url);
const seconds = (from) => (performance.now() - from) / 1000;

/** Makes one track as the page does and prints what it took. */
async function one(track, version) {
  const wasm = await init({ module_or_path: readFileSync(new URL("../bindings/wasm/pkg/web/first_days_album_wasm_bg.wasm", import.meta.url)) });
  // The memory of the module: the size that it has reached, for it never shrinks.
  const memory = () => Math.round(wasm.memory.buffer.byteLength / 1e6);
  if (track === "genesis") {
    const said = estimate(album);
    const begin = performance.now();
    album.genesis_files();
    const took = seconds(begin);
    return { track, version, music: 308, took, first: took, memory: memory(), said };
  }
  let begin = performance.now();
  const stream = new album.Stream({ track, version });
  const block = new Float32Array(2 * 44_100);
  stream.fill(block);
  const first = seconds(begin);
  while (stream.fill(block));
  return { track, version, music: stream.frames / 44_100, took: seconds(begin), first, memory: memory() };
}

if (process.argv[2]) {
  console.log(JSON.stringify(await one(process.argv[2], Number(process.argv[3]))));
} else {
  console.log("track        music    made in    first second    memory of the module");
  for (const [track, version] of [["genesis", 1], ["clock", 1], ["clock", 2], ["clock", 3], ["heartbeat", 1], ["heartbeat", 2], ["heartbeat", 3]]) {
    const r = JSON.parse(execFileSync(process.execPath, [HERE, track, String(version)], { encoding: "utf8" }));
    const said = r.said ? `    the page would have said ${r.said.toFixed(0)} s` : "";
    console.log(`${`${track}-${version}`.padEnd(12)} ${r.music.toFixed(0).padStart(3)} s  ${r.took.toFixed(1).padStart(6)} s  ${r.first.toFixed(2).padStart(9)} s  ${String(r.memory).padStart(12)} MB${said}`);
  }
}
