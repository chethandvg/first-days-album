# First days album: WebAssembly bindings

WebAssembly build of [first-days-album](https://github.com/chethandvg/first-days-album) for browsers and Node: music about the first weeks of life, composed by a program from measured numbers, with a manifest that says where every note comes from. Function names match the Rust crate, and the samples are the same as in Rust and Python, which CI checks by their SHA-256. Nothing is a recording, and nothing is claimed about an effect on anybody.

```bash
npm install @chethandvg/first-days-album
```

In Node the package is ready as soon as it is loaded, with `require` or with `import`:

```js
const album = require("@chethandvg/first-days-album");

const request = { track: "clock", version: 3 };
const piece = album.compose(request); // its length, words, movements and marks
console.log(piece.title, piece.seconds, piece.marks[2].text);

const { wav, measured } = album.render(request); // the whole track as a WAV file, in memory
require("node:fs").writeFileSync("the-clock.wav", wav);
console.log(measured, album.manifest(request).layers.length);

const stream = new album.Stream(request); // or block by block, while it plays
const block = new Float32Array(2 * 4096); // left, right, left, right ...
while (stream.fill(block) > 0) {
  // hand the block to an AudioWorklet
}
stream.free();
```

Only `track` is needed in a request: `genesis`, `clock` or `heartbeat`, or its number. `version` goes from 1 to 3 (Genesis has one), `seed` gives another piece from the same data, and `data` other data for the clock. `tracks()` lists the tracks and says in `before`, and in one sentence in `card`, which ones let you hear the heartbeat of human embryos.

`data_notes`, `events`, `score`, `band`, `midi`, `manifest`, `pictures`, `picture`, `captions` and `fingerprint` give the piece as data; the TypeScript declarations that come with both builds say their arguments. The scenes of `picture` are `field`, `rings`, `cells` and `pulse` for Genesis, `ladder`, `orbit` and `rain` for the clock, `field`, `pulse` and `rain` for the heartbeat.

**Genesis** has no `Stream`: `genesis_files()` renders it as a whole, in about 20 seconds on a laptop, and needs about 1.1 GB of memory, which a WebAssembly module does not give back. Call it in a worker and end the worker, as [`web/genesis.js`](https://github.com/chethandvg/first-days-album/blob/main/web/genesis.js) does.

A block may take longer than it lasts when many notes begin at once, so make the sound ahead of time in a worker and let the audio thread only play it: [`web/shelf.js` and `web/queue.js`](https://github.com/chethandvg/first-days-album/tree/main/web) do this.

What cannot be played throws an `Error` that names what is wrong. Nothing is turned into something else on the way: a number has to be a number and not text or `null`, and a request a plain object, not a `Map`.

The `/web` build is for browsers. It is an ES module that fetches its `.wasm` file from beside itself, so wait for its default export once before calling anything. The bare name below needs a bundler or an import map; a page can also import the file by its path, `pkg/web/first_days_album_wasm.js`.

```js
import init, * as album from "@chethandvg/first-days-album/web";

await init();
console.log(album.version()); // "0.1.0"
```

If your bundler does not copy the `.wasm` file for you, import it by its path, `@chethandvg/first-days-album/pkg/web/first_days_album_wasm_bg.wasm`, and hand its address to the default export: `await init({ module_or_path: url })`.

## Building from source

These steps are for a clone of the repository, in `bindings/wasm`; the installed package holds only the two builds.

```bash
npm install
npm run build   # pkg/web for browsers, pkg/node for Node
npm test        # these bindings, and with them the parts of web/ that need no page
```

Building needs Rust with the `wasm32-unknown-unknown` target and the `wasm-bindgen` CLI at the version pinned in `Cargo.toml`.
