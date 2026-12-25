// `EFTD.exe --check`: walk through both games and report. Each page hands on to
// the next through sessionStorage.
addEventListener("load", () => {
  const KEY = "eftd-check";
  const found = JSON.parse(sessionStorage.getItem(KEY) || "[]");
  const done = () => window.ipc.postMessage(found.join("\n"));
  const note = line => { found.push(line); sessionStorage.setItem(KEY, JSON.stringify(found)); };
  const wait = (test, ms = 30000) => new Promise((ok, no) => {
    const t0 = performance.now();
    const look = () => { let r; try { r = test(); } catch (e) {} if (r) ok(r); else if (performance.now() - t0 > ms) no(new Error("timed out")); else setTimeout(look, 100); };
    look();
  });
  const page = location.pathname;
  const run = async () => {
    if (page === "/index.html" || page === "/") {
      const pics = [...document.images];
      await wait(() => pics.every(i => i.complete));
      note(`chooser: ${document.querySelectorAll("main a").length} games, ${pics.filter(i => i.naturalWidth).length} pictures`);
      note(`save from last time: ${localStorage.getItem("eftd-check-save") || "none"}`);
      localStorage.setItem("eftd-check-save", "kept");
      location.href = "1/index.html";
    } else if (page === "/1/index.html") {
      await wait(() => !document.getElementById("msg"));
      note("game 1: loaded");
      location.href = "../2/index.html";
    } else {
      await wait(() => window.EFTD && EFTD.hits().length);
      note(`game 2: loaded, version ${VERSION}`);
      // round 100 with sixty upgraded cats, at 4X
      EFTD.startGame("EFTD2|99|99999999|2323|");
      const G = EFTD.G;
      let cats = 0, seed = 7;
      const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
      for (let t = 0; cats < 60 && t < 20000; t++) {
        const k = cats % 10, id = G.place(k, Math.floor(rand() * 32), Math.floor(rand() * 19));
        if (id < 1) continue;
        const path = 1 + Math.floor(cats / 10) % 3;
        for (let i = 0; i < 3; i++) G.upgrade(id, path);
        cats++;
      }
      EFTD.set({ roundCard: false });
      EFTD.act("play");
      speed = 2;
      await new Promise(r => setTimeout(r, 3000));
      const frames = await new Promise(r => {
        const gaps = []; let last = performance.now(); const t0 = last;
        const tick = () => { const now = performance.now(); gaps.push(now - last); last = now; if (now - t0 > 5000) r(gaps); else requestAnimationFrame(tick); };
        requestAnimationFrame(tick);
      });
      const total = frames.reduce((a, b) => a + b, 0);
      frames.sort((a, b) => a - b);
      note(`packed round: ${cats} cats, ${Math.round(frames.length / total * 1000)} frames a second, slowest 1 in 20 took ${Math.round(frames[Math.floor(frames.length * 0.95)])} ms`);
      await document.documentElement.requestFullscreen();
      await new Promise(r => setTimeout(r, 1000));
      note(`full screen: ${innerWidth} x ${innerHeight} of ${screen.width} x ${screen.height}`);
      note("end");
      done();
    }
  };
  run().catch(e => { note(`FAILED on ${page}: ${e.message}`); done(); });
});
