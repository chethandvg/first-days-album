// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// For page.test.mjs: just enough of a browser for page.js and hall.js to run in Node. It draws nothing and plays nothing.

import { readFileSync } from "node:fs";

class Element extends EventTarget {
  constructor(name = "div") {
    super();
    const marks = new Set();
    Object.assign(this, { localName: name, children: [], attributes: {}, dataset: {}, parts: {}, hidden: false, text: "", value: "", style: { setProperty() {} } });
    this.classList = {
      toggle: (mark, on = !marks.has(mark)) => (on ? marks.add(mark) : marks.delete(mark)),
      add: (mark) => marks.add(mark),
      remove: (mark) => marks.delete(mark),
      contains: (mark) => marks.has(mark),
    };
  }
  get textContent() {
    return this.text + this.children.map((child) => child.textContent ?? child).join(" ");
  }
  set textContent(text) {
    this.children = [];
    this.text = String(text);
  }
  append(...children) {
    this.children.push(...children);
  }
  replaceChildren(...children) {
    this.text = "";
    this.children = children;
  }
  setAttribute(name, value) {
    this.attributes[name] = String(value);
  }
  getAttribute(name) {
    return this.attributes[name] ?? null;
  }
  /** The parts that the kit puts into its elements, and the last child of the QR code. */
  querySelector(name) {
    return (this.parts[name] ??= new Element(name));
  }
  get lastElementChild() {
    return this.querySelector(":last-child");
  }
  getBoundingClientRect() {
    return { top: 0, left: 0, width: 640, height: 360 };
  }
  /** What a hand does. */
  press(more = {}) {
    this.dispatchEvent(Object.assign(new Event("click"), more));
    this.onclick?.();
  }
  /** dj-knob */
  set(value, { quiet = false } = {}) {
    this.value = value;
    if (!quiet) this.dispatchEvent(new Event("input"));
  }
  sync() {}
  focus() {}
  requestFullscreen() {
    return Promise.resolve();
  }
}

/** Puts a page with the elements of index.html at an address into the globals, and gives what a test asks for. */
export function open(address) {
  const html = readFileSync(new URL("../../index.html", import.meta.url), "utf8");
  const elements = Object.fromEntries([...html.matchAll(/<([\w-]+)[^>]*\bid="([^"]+)"[^>]*>/g)].map(([tag, name, id]) => [id, Object.assign(new Element(name), { hidden: / hidden>/.test(tag) })]));
  elements.volume.value = 0.3;
  const inputs = {};
  const workers = [];
  const faults = [];
  const nodes = () => ({ connect: (to) => to, disconnect() {}, port: { postMessage() {} } });
  class Context extends EventTarget {
    state = "suspended";
    currentTime = 0;
    audioWorklet = { addModule: async () => {} };
    become(state) {
      this.state = state;
      this.dispatchEvent(new Event("statechange"));
    }
    resume = async () => this.become("running");
    suspend = async () => this.become("suspended");
    close = async () => this.become("closed");
  }
  const page = new EventTarget();
  const here = Object.assign(new URL(address), { reload: () => faults.push("reload") });
  Object.assign(globalThis, {
    window: page,
    addEventListener: page.addEventListener.bind(page),
    location: here,
    history: { replaceState: (state, title, to) => (here.hash = to) },
    matchMedia: () => ({ matches: false }),
    localStorage: { getItem: () => null, setItem() {} },
    document: Object.assign(new EventTarget(), {
      title: "",
      visibilityState: "visible",
      fullscreenElement: null,
      body: new Element("body"),
      createElement: (name) => new Element(name),
      getElementById(id) {
        if (!elements[id]) throw new Error(`index.html has no element ${id}`);
        return elements[id];
      },
      querySelector: (selector) => (inputs[selector] ??= new Element("input")),
    }),
    Worker: class {
      constructor(url) {
        Object.assign(this, { name: String(url).split("/").at(-1), sent: [] });
        workers.push(this);
      }
      postMessage(message) {
        this.sent.push(message);
      }
      terminate() {
        this.ended = true;
      }
    },
    AudioContext: Context,
    AudioWorkletNode: function () {
      return nodes();
    },
    GainNode: function () {
      return { ...nodes(), gain: { setTargetAtTime() {}, cancelScheduledValues() {}, setValueAtTime() {}, linearRampToValueAtTime() {} } };
    },
  });
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { wakeLock: { request: async () => ({ released: false, release: async () => {} }) } } });
  const network = globalThis.fetch;
  globalThis.fetch = async (from) => {
    const url = String(from.url ?? from);
    return url.startsWith("file:") ? new Response(readFileSync(new URL(url)), { headers: { "Content-Type": "application/wasm" } }) : network(from);
  };
  process.on("unhandledRejection", (error) => faults.push(error));
  const key = (name) => page.dispatchEvent(Object.assign(new Event("keydown", { cancelable: true }), { key: name }));
  return { elements, workers, faults, key };
}
