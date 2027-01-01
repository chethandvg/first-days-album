// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// Puts the page together in dist/, a folder of plain files that any web server can serve. Needs the WebAssembly build
// (cd ../bindings/wasm && npm run build) and npm install in this folder.
//
//   node build.mjs [folder]

import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = fileURLToPath(new URL(".", import.meta.url));
const OWN = ["index.html", "page.css", "page.webmanifest", "icon.svg", "sw.js", ...["genesis", "hall", "notes", "page", "player", "qr", "queue", "shelf", "show", "worker", "worklet"].map((name) => `${name}.js`)];
const MARK = "This folder is made by web/build.mjs and is emptied by it.\n";

export const sha256 = (data, form = "hex") => createHash("sha256").update(data).digest(form);

/** Every file under a folder, as paths with slashes. */
export const filesIn = (folder) =>
  readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(folder, join(entry.parentPath, entry.name)).replaceAll("\\", "/"))
    .sort();

export function build(out = join(HERE, "dist")) {
  const wasm = join(HERE, "../bindings/wasm/pkg/web");
  if (!existsSync(join(wasm, "first_days_album_wasm_bg.wasm"))) throw new Error("the WebAssembly build is missing: cd bindings/wasm && npm install && npm run build");
  const vendor = ["design-system", "visuals-core"].map((name) => [name, join(HERE, "node_modules/@chethandvg", name)]);
  for (const [name, folder] of vendor) if (!existsSync(folder)) throw new Error(`${name} is missing: npm install in web/`);
  // Only a folder that this program made is emptied.
  if (existsSync(out)) {
    if (readdirSync(out).length && !existsSync(join(out, "MADE.txt"))) throw new Error(`${out} has files that are not from here`);
    rmSync(out, { recursive: true });
  }
  mkdirSync(join(out, "wasm"), { recursive: true });
  writeFileSync(join(out, "MADE.txt"), MARK);
  for (const file of OWN) cpSync(join(HERE, file), join(out, file));
  cpSync(join(HERE, "../LICENSE"), join(out, "LICENSE"));
  for (const file of ["first_days_album_wasm.js", "first_days_album_wasm_bg.wasm"]) cpSync(join(wasm, file), join(out, "wasm", file));
  for (const [name, folder] of vendor) {
    // node.js of visuals-core is for Node only.
    cpSync(join(folder, "src"), join(out, "vendor", name, "src"), { recursive: true, filter: (file) => !file.endsWith("node.js") });
    for (const file of ["LICENSE", "NOTICE"]) cpSync(join(folder, file), join(out, "vendor", name, file));
  }
  // The one script that stands in the page itself is allowed by its hash.
  const page = readFileSync(join(out, "index.html"), "utf8").replaceAll("\r\n", "\n");
  const map = /<script type="importmap">([\s\S]*?)<\/script>/.exec(page)[1];
  writeFileSync(join(out, "index.html"), page.replace("'IMPORTMAP'", `'sha256-${sha256(map, "base64")}'`));
  const files = filesIn(out).filter((file) => !["sw.js", "MADE.txt"].includes(file));
  const hash = sha256(files.map((file) => `${file} ${sha256(readFileSync(join(out, file)))}`).join("\n")).slice(0, 16);
  const keeper = readFileSync(join(out, "sw.js"), "utf8")
    .replace('const FILES = ["./"];', `const FILES = ${JSON.stringify(["./", ...files], null, 2)};`)
    .replace("first-days-dev", `first-days-${hash}`);
  writeFileSync(join(out, "sw.js"), keeper);
  return { out, files };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { out, files } = build(process.argv[2]);
  console.log(`${files.length} files in ${out}`);
}
