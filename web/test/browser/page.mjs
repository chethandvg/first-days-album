// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
//
// The page and the installation in Chromium, Firefox and WebKit. Not part of `npm test`: it needs the browsers and dist/.
//
//   npx playwright install chromium firefox webkit
//   npm run build && npm run test:browser          all three; BROWSERS=chromium for one

import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import * as playwright from "playwright";
import { serve } from "../../serve.mjs";

let server;
let home;
before(async () => {
  server = await serve();
  home = `http://localhost:${server.address().port}/`;
});
after(() => server.close());

/** Opens the page and gives it to `use`. A complaint of the page, or a request to another server, fails the test. */
async function visit(engine, use, { address = "", mute = false, ...options } = {}) {
  const args = engine === "chromium" ? ["--autoplay-policy=no-user-gesture-required"] : [];
  const browser = await playwright[engine].launch({ args });
  try {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, ...options });
    if (mute) await context.addInitScript(() => delete globalThis.AudioContext);
    const page = await context.newPage();
    const wrong = [];
    page.on("pageerror", (error) => wrong.push(error.message));
    page.on("console", (message) => message.type() === "error" && wrong.push(message.text()));
    page.on("request", (request) => !request.url().startsWith(home) && !/^(data|blob):/.test(request.url()) && wrong.push(request.url()));
    await page.goto(home + address);
    await page.waitForFunction(() => document.body.dataset.ready === "yes", null, { timeout: 60000 });
    await use(page, context);
    assert.deepEqual(wrong, []);
  } finally {
    await browser.close();
  }
}
/** What this browser has. The WebKit of Playwright for Windows has no Web Audio (those for Linux and macOS do), and none of them keeps a page. */
const having = {};
async function has(engine) {
  return (having[engine] ??= (async () => {
    const browser = await playwright[engine].launch();
    try {
      const page = await browser.newPage();
      await page.goto(home);
      return { sound: await page.evaluate(() => "AudioContext" in window), offline: engine !== "webkit" };
    } finally {
      await browser.close();
    }
  })());
}
/** A test that needs one of these. */
const needs = (what, engine, name, options, body) => test(`${engine}: ${name}`, options, async (t) => ((await has(engine))[what] ? body() : t.skip(`this ${engine} ${what === "sound" ? "has no Web Audio" : "keeps no pages"}`)));
const button = (page, id) => page.locator(`#${id} button`);
const until = (page, condition, timeout = 30000) => page.waitForFunction(condition, null, { timeout });
/** The largest sample in the next second behind the volume. */
const loudest = (page) => page.evaluate(async () => {
  const { context, level } = firstDays.player;
  const ear = new AnalyserNode(context, { fftSize: 32768 });
  level.connect(ear);
  await new Promise((done) => setTimeout(done, 1000));
  const data = new Float32Array(ear.fftSize);
  ear.getFloatTimeDomainData(data);
  level.disconnect(ear);
  return data.reduce((most, v) => Math.max(most, Math.abs(v)), 0);
});
/** How many different colours a canvas shows: a picture has many. */
const colours = (page, id) => page.evaluate((name) => {
  const canvas = document.getElementById(name).shadowRoot.querySelector("canvas");
  const { data } = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height);
  const seen = new Set();
  for (let i = 0; i < data.length; i += 404) seen.add((data[i] << 16) | (data[i + 1] << 8) | data[i + 2]);
  return seen.size;
}, id);

for (const engine of (process.env.BROWSERS ?? "chromium,firefox,webkit").split(",")) {
  needs("sound", engine, `it plays, softly at first, pauses, goes on, goes to a place and changes the track`, { timeout: 120000 }, async () => {
    await visit(engine, async (page) => {
      assert.equal(await page.locator("#title").textContent(), "Thirty-nine");
      await button(page, "play").click();
      await until(page, () => firstDays.player.position > 6);
      const loud = await loudest(page);
      assert.ok(loud > 0.005 && loud < 0.3, `${loud}`);
      assert.ok((await colours(page, "scene")) > 20);
      await button(page, "play").click();
      await until(page, () => firstDays.player.context.state === "suspended");
      await button(page, "play").click();
      await until(page, () => firstDays.player.state === "playing");
      await page.locator("#place input").press("PageDown");
      await page.locator("#place input").press("PageUp");
      await page.locator("#place input").press("PageUp");
      // Every press is half a minute, from the beginning on.
      await until(page, () => firstDays.player.position > 60 && firstDays.player.position < 90 && firstDays.player.state === "playing");
      assert.match(await page.locator("#now").textContent(), /mouse|neck/);
      await page.locator('input[value="heartbeat"]').check();
      await until(page, () => firstDays.player.request.track === "heartbeat" && firstDays.player.position > 2);
      assert.equal(await page.locator("#before").isVisible(), true);
      assert.ok((await loudest(page)) > 0.002);
      assert.equal(await page.evaluate(() => firstDays.player.mark.missed), 0);
    });
  });

  test(`${engine}: without Web Audio the page says why it is silent`, { timeout: 60000 }, async () => {
    await visit(engine, async (page) => {
      await button(page, "play").click();
      await page.waitForFunction(() => /could not start the sound: it has no Web Audio/.test(document.getElementById("problem").textContent));
      assert.equal((await button(page, "play").textContent()).trim(), "Play");
    }, { mute: true });
  });

  test(`${engine}: a note says where it comes from, from the picture and from the keyboard`, { timeout: 60000 }, async () => {
    await visit(engine, async (page) => {
      await page.locator("#place input").press("PageUp");
      await page.waitForTimeout(500);
      await page.locator("#scene").click({ position: { x: 300, y: 60 } });
      assert.ok((await page.locator("#notes li").count()) > 2);
      await button(page, "ask").press("Enter");
      assert.match(await page.locator("#notes").textContent(), /Hz/);
      await page.locator("#manifest summary").click();
      await until(page, () => document.querySelectorAll("#layers dt").length > 8);
      const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "MIDI" }).click()]);
      assert.equal(download.suggestedFilename(), "clock-1.mid");
    });
  });

  needs("sound", engine, `Genesis is rendered here and plays`, { timeout: 240000 }, async () => {
    await visit(engine, async (page) => {
      await button(page, "play").click();
      await page.locator("#making").waitFor();
      assert.ok(await page.evaluate(() => firstDays.player.genesis));
      await until(page, () => firstDays.player.position > 3, 200000);
      assert.equal(await page.evaluate(() => firstDays.player.genesis), null);
      assert.ok((await loudest(page)) > 0.001);
    }, { address: "#track=genesis" });
  });

  needs("offline", engine, `it opens and plays without a network`, { timeout: 120000 }, async () => {
    await visit(engine, async (page, context) => {
      await until(page, () => document.getElementById("offline").textContent.includes("without a network"), 60000);
      await context.setOffline(true);
      await page.reload();
      await until(page, () => document.body.dataset.ready === "yes", 60000);
      await button(page, "play").click();
      await until(page, () => firstDays.player.position > 2);
    });
  });

  test(`${engine}: every track and version stands at every width without sideways scrolling`, { timeout: 180000 }, async () => {
    for (const width of [320, 768, 1440]) {
      await visit(engine, async (page) => {
        for (const track of ["genesis", "clock", "heartbeat"]) {
          await page.locator(`input[value="${track}"]`).check();
          const { wide, versions } = await page.evaluate(() => ({ wide: document.documentElement.scrollWidth - innerWidth, versions: document.querySelectorAll("#versions button").length }));
          assert.ok(wide <= 0, `${track}: ${wide} px too wide at ${width}`);
          assert.equal(versions, track === "genesis" ? 1 : 3);
        }
      }, { viewport: { width, height: 800 }, reducedMotion: width === 768 ? "reduce" : "no-preference" });
    }
  });

  needs("sound", engine, `the installation runs without sound, with sound after Start, and hides its desk and its pointer`, { timeout: 120000 }, async () => {
    await visit(engine, async (page) => {
      assert.equal(await page.locator("#hall").isVisible(), true);
      assert.equal(await page.locator("#album").isVisible(), false);
      assert.equal(await page.locator("#hall-leave").isVisible(), false);
      assert.match(await page.locator("#hall-url").textContent(), /example\.org/);
      await until(page, () => !document.getElementById("hall").classList.contains("title"));
      assert.equal(await page.evaluate(() => firstDays.player.state), "idle");
      await button(page, "hall-start").click();
      await until(page, () => firstDays.player.position > 2, 60000);
      assert.ok((await loudest(page)) > 0.005);
      assert.ok((await colours(page, "hall-scene")) > 20);
      await until(page, () => document.getElementById("hall").classList.contains("alone"));
      assert.equal(await page.locator("#hall-desk").isVisible(), false);
      assert.equal(await page.locator("#hall").evaluate((e) => getComputedStyle(e).cursor), "none");
      await page.mouse.move(200, 200);
      assert.equal(await page.locator("#hall-desk").isVisible(), false);
      await page.keyboard.press("a");
      assert.equal(await page.locator("#hall-desk").isVisible(), true);
      // The sound device goes away: the picture stays, and the sound is asked for again.
      await page.evaluate(() => firstDays.player.context.close());
      await until(page, () => /lost/.test(document.getElementById("hall-state").textContent));
      await until(page, () => firstDays.player.state === "playing", 60000);
      assert.ok((await loudest(page)) > 0.005, "the sound is back");
    }, { address: "?mode=installation&tracks=2.3,3&link=https://example.org/album" });
  });

  needs("sound", engine, `the full screen plays the chosen track at once, and says before a heartbeat that one comes`, { timeout: 120000 }, async () => {
    await visit(engine, async (page) => {
      await button(page, "hall-key").click();
      await page.locator("#hall").waitFor();
      assert.equal(await page.locator("#hall-title").textContent(), "Thirty-nine");
      await until(page, () => firstDays.player.request?.track === "clock" && firstDays.player.position > 2, 30000);
      assert.ok((await loudest(page)) > 0.002);
      assert.match(await page.locator("#hall-line").textContent(), /^Segment/);
      await button(page, "hall-leave").click();
      await page.locator('input[value="heartbeat"]').check();
      await button(page, "hall-key").click();
      await page.locator("#hall").waitFor(); // what sounded before fades out first
      assert.match(await page.locator("#hall-note").textContent(), /heartbeat of human embryos/);
      const { below, wide } = await page.evaluate(() => {
        const { bottom, right } = document.getElementById("hall-note").getBoundingClientRect();
        return { below: bottom - innerHeight, wide: right - innerWidth };
      });
      assert.ok(below <= 0 && wide <= 0, "the note stands inside the screen");
    });
  });

  test(`${engine}: a wrong address says why`, { timeout: 60000 }, async () => {
    await visit(engine, async (page) => {
      assert.match(await page.locator("#problem").textContent(), /not there.*genesis/);
      assert.equal(await page.locator("#title").textContent(), "Thirty-nine");
    }, { address: "#track=drums" });
    await visit(engine, async (page) => {
      assert.match(await page.locator("#problem").textContent(), /no time of day/);
    }, { address: "?from=25" });
  });

  needs("sound", engine, `the page works from the keyboard`, { timeout: 60000 }, async () => {
    await visit(engine, async (page) => {
      await page.locator('input[value="clock"]').focus();
      await page.keyboard.press("ArrowDown");
      assert.equal(await page.locator("#title").textContent(), "First heartbeat");
      await page.locator("body").click({ position: { x: 5, y: 5 } });
      await page.evaluate(() => document.activeElement.blur());
      await page.keyboard.press("Space");
      await until(page, () => firstDays.player.state === "playing");
      assert.equal((await button(page, "play").textContent()).trim(), "Pause");
    });
  });
}
