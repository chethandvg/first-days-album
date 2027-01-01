// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// Serves dist/ on this computer only. Any other web server does as well.
//
//   node serve.mjs [port]       then open http://localhost:8851/

import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const DIST = fileURLToPath(new URL("dist", import.meta.url));
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".webmanifest": "application/manifest+json" };

/** The file for an address's path, or null; never one outside the folder. */
export function fileFor(pathname, folder = DIST) {
  let path;
  try {
    path = resolve(join(folder, decodeURIComponent(pathname)));
  } catch {
    return null;
  }
  if (path !== folder && !path.startsWith(folder + sep)) return null;
  if (path === folder) path = join(folder, "index.html");
  return existsSync(path) && statSync(path).isFile() ? path : null;
}

/** Starts the server and gives it back once it listens. */
export function serve(port = 0) {
  const server = createServer((request, response) => {
    const file = fileFor(new URL(request.url, "http://localhost").pathname);
    if (!file) return void response.writeHead(404).end("There is no such file.");
    response.writeHead(200, { "Content-Type": TYPES[extname(file)] ?? "text/plain; charset=utf-8", "Cache-Control": "no-cache" });
    createReadStream(file).pipe(response);
  });
  return new Promise((done, failed) => server.once("error", failed).listen(port, "127.0.0.1", () => done(server)));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (!existsSync(DIST)) throw new Error("dist/ is missing: npm run build");
  const server = await serve(Number(process.argv[2] ?? 8851));
  console.log(`Open http://localhost:${server.address().port}/ (Ctrl+C stops it)`);
}
