// Says where the grid is on the screen (WHERE in tools/ruler.py), once the page has settled.
const where = () => {
  const m = document.querySelector("main"); if (m) { const r = m.getBoundingClientRect(); return [r.left, r.width / 33, r.top, r.height / 20, 33, 20]; }
  if (typeof onScreen === "function" && typeof gx === "function") { const a = onScreen(gx(0), gy(0)), b = onScreen(gx(1), gy(1)); return [a[0], b[0] - a[0], a[1], b[1] - a[1], COLS, ROWS]; }
  if (inMenu) { const U = Math.min(innerWidth / 33, innerHeight / 20); return [innerWidth / 2 - 16.5 * U, U, innerHeight / 2 - 10 * U, U, 33, 20]; }   // its main menu has game 2's cells
  const r = cv.getBoundingClientRect(), k = r.width / W, u = rowH() * k; return [r.left + mapOX * k, u, r.top + rowY(0) * k, u, Math.floor((W - mapOX) / rowH() + 0.01), railRows()];
};
const settled = async (test, then) => { for (;;) { try { if (test()) break; } catch (e) {} await new Promise(r => setTimeout(r, 100)); } if (then) then(); await new Promise(r => setTimeout(r, 2500)); window.ipc.postMessage(JSON.stringify([...where(), innerWidth, innerHeight])); };
