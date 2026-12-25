// Runs before each page of the PC game. Full screen is the window's job here,
// so the game's own Full Screen button asks the program for it. It stays that
// way from one page to the next.
(() => {
  if (!window.ipc) return;
  const KEY = "eftd-full";
  let full = sessionStorage.getItem(KEY) === "1";
  const set = on => {
    full = on;
    sessionStorage.setItem(KEY, on ? "1" : "0");
    window.ipc.postMessage(on ? "full:1" : "full:0");
    document.dispatchEvent(new Event("fullscreenchange"));
    return Promise.resolve();
  };
  Object.defineProperty(document, "fullscreenEnabled", { get: () => true });
  Object.defineProperty(document, "fullscreenElement", { get: () => (full ? document.documentElement : null) });
  Element.prototype.requestFullscreen = () => set(true);
  document.exitFullscreen = () => set(false);
})();
