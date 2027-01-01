// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// For page.test.mjs: the two packages that need a browser are left out, and the WebAssembly module is taken from its build.

const nothing = (code) => `data:text/javascript,${encodeURIComponent(code)}`;
const OTHERS = {
  "@chethandvg/design-system": nothing("export const announce = () => {}, setMotion = (x) => (globalThis.motion = x), setTheme = (x) => (globalThis.theme = x);"),
  "@chethandvg/visuals-core/player.js": nothing("export {};"),
  "./wasm/first_days_album_wasm.js": new URL("../../../bindings/wasm/pkg/web/first_days_album_wasm.js", import.meta.url).href,
};
export const resolve = (name, context, next) => (OTHERS[name] ? { url: OTHERS[name], format: "module", shortCircuit: true } : next(name, context));
