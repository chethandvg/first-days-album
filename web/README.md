# The page

The album in a browser: choose a track, press Play, press the picture to ask where a note comes from. The sound is made on the listener's device by the WebAssembly build in [`../bindings/wasm`](../bindings/wasm); there are no audio files, no account and no tracking, the page's own rules forbid it to ask any other server, and once it has been opened it opens without a network too. With `?mode=installation` it runs by itself in a room: [`../docs/installation.md`](../docs/installation.md).

```bash
cd ../bindings/wasm && npm install && npm run build   # the album
cd ../../web && npm install && npm run build          # the page, in dist/
npm run serve                                         # http://localhost:8851/
```

That needs Node 22 or later, Rust with its target `wasm32-unknown-unknown`, and `wasm-bindgen` in the version that [`../bindings/wasm/Cargo.toml`](../bindings/wasm/Cargo.toml) names.

`dist/` is a folder of plain files that any web server can serve, over HTTPS or on localhost; browsers allow neither an AudioWorklet nor offline use elsewhere.

The workflow [`pages`](../.github/workflows/pages.yml) does the same and puts the folder on GitHub Pages; it is started by hand.

| File | What it does |
|---|---|
| `shelf.js` | the tracks as whole tapes in memory, made ahead of time, three at most; Genesis stays once it is made |
| `queue.js` | the way of the sound to the audio thread: eight buffers of half a second that go round |
| `worker.js`, `worklet.js` | the two threads around them |
| `genesis.js` | renders Genesis in a worker of its own, which is ended afterwards and so gives a gigabyte back |
| `player.js` | play, pause, place and volume; what happens when the device takes the sound away |
| `notes.js` | "Where does this note come from?" in plain words, and the words of a moment |
| `show.js`, `hall.js` | the installation: what runs when, and what is seen |
| `qr.js` | the QR code with the address of the page |
| `page.js`, `index.html`, `page.css` | what is seen, with the controls of design-system and the pictures of visuals-core |
| `sw.js` | keeps the page for use without a network |
| `build.mjs`, `serve.mjs` | put it together, and serve it on this computer |

`npm test` tests all of this in Node, the page itself against a stand-in for the browser that draws and plays nothing; all but the page and the finished folder also run with `npm test` in `../bindings/wasm`, as CI does. `npm run test:browser` opens the page and the installation in Chromium, Firefox and WebKit; it needs `npx playwright install` first. `npm run test:pictures` looks for flashes in every picture. `npm run measure` says how long each track takes to make here, and how much memory.

The page begins with track 2, which plays at once, and with the volume at 30 %: nobody knows how loud the device was left. The full screen begins with the track that is chosen, and in an installation without a list with track 2. Tracks 2 and 3 are played 2.1 dB softer than their files, so that they stand beside Genesis. The address holds the choice (`#track=heartbeat&version=2`), so a bookmark brings it back.
