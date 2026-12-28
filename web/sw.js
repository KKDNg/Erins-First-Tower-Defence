// Offline play (his yes, 28 Dec): keeps a copy of the whole site on the phone, so both games open without internet.
// Registered by index.html, on the live site only. pages.yml puts the version in, so every new version changes this file and the phone fetches a new copy.
// The copy is always one whole version: a new one takes over only once every file of it is here. Saves are not in here (they are in localStorage), so an update never touches them.
const VERSION = "dev";
const KEEP = "eftd-" + VERSION;
// Every file the site needs. tools/offline.py and pages.yml check that none is missing.
const FILES = [
  "index.html", "manifest.json", "pics/1.jpg", "pics/2.jpg", "icons/apple-touch-icon.png", "icons/icon-192.png", "icons/icon-512.png",
  "1/index.html", "1/catpop.wasm", "1/sfx/ice_freeze.wav", "1/sfx/sniper_shot.wav",
  "2/index.html", "2/eftd.wasm", "2/fonts/AtkinsonHyperlegibleMono.ttf", "2/fonts/AtkinsonHyperlegibleNext.ttf",
];
const HOME = new URL("./", self.location).href;
// Game 2's page asks for its rules by version (eftd.wasm?v=...), so they are kept under that name: a page never gets another version's rules.
const nameOf = f => HOME + f + (f === "2/eftd.wasm" ? "?v=" + VERSION : "");

self.addEventListener("install", e => e.waitUntil((async () => {
  const got = await Promise.all(FILES.map(async f => {
    const r = await fetch(HOME + f + "?v=" + VERSION, {cache: "reload"});
    if (!r.ok) throw new Error(f + ": " + r.status);
    return [f, r];
  }));
  // the website can be halfway through an update: then try again another time
  const page = await got.find(([f]) => f === "2/index.html")[1].clone().text();
  if (!page.includes(`const VERSION = "${VERSION}"`)) throw new Error("not all of " + VERSION + " is online yet");
  const box = await caches.open(KEEP);
  await Promise.all(got.map(([f, r]) => box.put(nameOf(f), r)));
  await self.skipWaiting();
})()));

self.addEventListener("activate", e => e.waitUntil((async () => {
  // keep the version before this one too: a game that is open right now may still be loading from it
  const old = (await caches.keys()).filter(k => k.startsWith("eftd-") && k !== KEEP);
  await Promise.all(old.slice(0, -1).map(k => caches.delete(k)));
  await self.clients.claim();
})()));

self.addEventListener("fetch", e => {
  const u = new URL(e.request.url);
  if (e.request.method !== "GET" || !u.href.startsWith(HOME)) return;
  const f = u.pathname.slice(new URL(HOME).pathname.length), name = HOME + (f === "" || f.endsWith("/") ? f + "index.html" : f);
  e.respondWith((async () => {
    const mine = await caches.open(KEEP);
    const hit = f === "2/eftd.wasm" ? await caches.match(u.href) : await mine.match(name);
    return hit || fetch(e.request);
  })());
});
