// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// Renders Genesis in a worker of its own. That takes about 1.1 GB of memory, which a WebAssembly module does not give back: so
// the page ends this worker as soon as it has the file. The package cannot say how far it is; so a small piece of work is timed
// first, and from it the page is told how long the large one will take here.

/** How many times longer Genesis takes than the small piece of work: measured by web/measure.mjs. */
export const TIMES = 60;

/** The seconds that Genesis will take on this device. */
export function estimate(module, now = () => performance.now()) {
  const begin = now();
  module.fingerprint({ track: "clock" }, 0, 10);
  return (TIMES * (now() - begin)) / 1000;
}

if (typeof WorkerGlobalScope !== "undefined") {
  try {
    const album = await import("./wasm/first_days_album_wasm.js");
    await album.default();
    postMessage({ seconds: estimate(album) });
    const { wav, manifest_json } = album.genesis_files();
    postMessage({ wav, manifest: JSON.parse(manifest_json) }, [wav.buffer]);
  } catch (error) {
    postMessage({ problem: String(error?.message ?? error) });
  }
}
