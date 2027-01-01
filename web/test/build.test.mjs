// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// The finished folder: every file it names is there, it is kept for offline use, and nothing in it asks another server.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, posix } from "node:path";
import { after, before, test } from "node:test";
import { build, filesIn, sha256 } from "../build.mjs";
import { fileFor } from "../serve.mjs";

let base;
let out;
let files;
before(() => {
  base = mkdtempSync(join(tmpdir(), "first-days-"));
  ({ out, files } = build(join(base, "page")));
});
after(() => rmSync(base, { recursive: true }));

const read = (file) => readFileSync(join(out, file), "utf8");

test("every module that is imported is there and can be read", () => {
  const map = JSON.parse(/<script type="importmap">([\s\S]*?)<\/script>/.exec(read("index.html"))[1]).imports;
  const seen = new Set();
  const walk = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    assert.ok(files.includes(file), `${file} is missing`);
    execFileSync(process.execPath, ["--check", join(out, file)]);
    const code = read(file).replace(/^\s*(\/\/|\*|\/\*).*$/gm, "");
    for (const [, name] of code.matchAll(/(?:^|\n)\s*(?:import|(?:import|export)\b[^;"'=]*?\bfrom)\s*["']([^"']+)["']/g)) {
      const target = map[name] ?? name;
      assert.match(target, /^\.\.?\//, `${file} imports ${name}`);
      walk(map[name] ? target.slice(2) : posix.join(posix.dirname(file), target));
    }
    // What a module fetches by its own address.
    for (const [, name] of code.matchAll(/(?:new URL|import)\("([^"]+)"(?:, import\.meta\.url)?\)/g)) assert.ok(files.includes(posix.join(posix.dirname(file), name)), `${file} names ${name}`);
  };
  ["page.js", "worker.js", "genesis.js", "worklet.js"].forEach(walk);
  assert.ok(seen.size > 20, `${seen.size} modules`);
  execFileSync(process.execPath, ["--check", join(out, "sw.js")]);
});

test("the page names only files that are there, and allows its own import map and no other script", () => {
  const page = read("index.html");
  for (const [, name] of page.matchAll(/(?:href|src)="([^"#]+)"/g)) if (!/^https:\/\/(github\.com\/chethandvg|creativecommons\.org)\//.test(name)) assert.ok(files.includes(name), name);
  const [, map] = /<script type="importmap">([\s\S]*?)<\/script>/.exec(page.replaceAll("\r\n", "\n"));
  assert.ok(page.includes(`'sha256-${sha256(map, "base64")}'`));
  assert.ok(!page.includes("IMPORTMAP"));
  assert.match(page, /default-src 'none'; .*connect-src 'self'/);
  // Every element that the page's script asks for by its id stands in the page.
  const ids = new Set([...page.matchAll(/\bid="([^"]+)"/g)].map(([, id]) => id));
  for (const file of ["page.js", "hall.js"]) for (const [, id] of read(file).matchAll(/(?:\$|say)\("([^"]+)"/g)) assert.ok(ids.has(id), `${file}: no element ${id}`);
});

test("everything is kept for a time without a network, under a name that changes with the files", () => {
  const keeper = read("sw.js");
  const kept = JSON.parse(/const FILES = (\[[\s\S]*?\]);/.exec(keeper)[1]);
  assert.deepEqual(kept, ["./", ...files]);
  assert.deepEqual(files, filesIn(out).filter((f) => !["sw.js", "MADE.txt"].includes(f)));
  assert.match(keeper, /const STORE = "first-days-[0-9a-f]{16}"/);
});

test("no file of the page's own loads anything from another server", () => {
  for (const file of files.filter((f) => /\.(js|css|html|webmanifest|svg)$/.test(f))) {
    const code = read(file);
    const calls = [...code.matchAll(/(?:@import\s+|url\(|fetch\(|import\(|src=|importScripts\()\s*["']?(https?:\/\/[^"')\s]+)/g)].map(([, url]) => url);
    assert.deepEqual(calls, [], file);
  }
});

test("a folder with other files in it is not emptied, and the server stays in its folder", () => {
  const other = mkdtempSync(join(base, "other-"));
  writeFileSync(join(other, "letter.txt"), "mine");
  assert.throws(() => build(other), /not from here/);
  assert.equal(readFileSync(join(other, "letter.txt"), "utf8"), "mine");
  assert.equal(fileFor("/", out), join(out, "index.html"));
  assert.equal(fileFor("/../other", out), null);
  assert.equal(fileFor("/%2e%2e%2fother", out), null);
  assert.equal(fileFor("/%", out), null);
  assert.equal(fileFor("/wasm", out), null);
});
