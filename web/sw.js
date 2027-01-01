// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
// Keeps the page on the device, so that it opens without a network. build.mjs writes the files and their hash in here.

const FILES = ["./"];
const STORE = "first-days-dev";

addEventListener("install", (event) => {
  // A new version waits until every page of the old one is closed, so no page ever has files of two versions.
  event.waitUntil(caches.open(STORE).then((store) => store.addAll(FILES.map((file) => new Request(file, { cache: "reload" })))));
});

addEventListener("activate", (event) => {
  const old = (names) => names.filter((name) => name.startsWith("first-days-") && name !== STORE);
  event.waitUntil(caches.keys().then((names) => Promise.all(old(names).map((name) => caches.delete(name)))).then(() => clients.claim()));
});

addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  if (event.request.method !== "GET" || url.origin !== location.origin) return;
  event.respondWith(caches.open(STORE).then(async (store) => (await store.match(event.request, { ignoreSearch: true })) ?? fetch(event.request)));
});
