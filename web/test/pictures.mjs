// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// Every picture of the album from beginning to end through the flash check of visuals-core (WCAG 2.3.1). It takes some minutes,
// so it is not part of `npm test`. Needs @napi-rs/canvas, which visuals-core draws with outside of a browser:
//
//   npm run test:pictures -- --visuals ../../visuals-core/bin/visuals.mjs      without it, the installed command `visuals`

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

const album = createRequire(import.meta.url)("../../bindings/wasm/pkg/node/first_days_album_wasm.js");
const at = process.argv.indexOf("--visuals");
const script = at > 0 ? process.argv[at + 1] : null;
const folder = mkdtempSync(join(tmpdir(), "first-days-"));
try {
  let checked = 0;
  for (const { name: track, versions } of album.tracks()) {
    for (const { number: version } of versions) {
      album.pictures({ track, version }).forEach((picture, i) => {
        const file = join(folder, `${track}-${version}-${i + 1}.json`);
        writeFileSync(file, JSON.stringify(picture));
        const args = ["check", "-", file, "--size", "1920x1080"];
        const { status, stdout, stderr } = script ? spawnSync(process.execPath, [script, ...args], { encoding: "utf8" }) : spawnSync("visuals", args, { encoding: "utf8", shell: process.platform === "win32" });
        console.log(`${track}-${version}, movement ${i + 1}: ${stdout.trim() || stderr}`);
        assert.equal(status, 0);
        assert.match(stdout, /passes/);
        checked += 1;
      });
    }
  }
  console.log(`${checked} pictures pass`);
} finally {
  rmSync(folder, { recursive: true });
}
