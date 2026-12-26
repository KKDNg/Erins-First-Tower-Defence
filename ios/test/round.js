// page: 2/index.html
settled(() => window.EFTD && EFTD.hits().length, () => {
  EFTD.startGame("EFTD2|29|99999999|2323|");
  let cats = 0, seed = 7;
  const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let t = 0; cats < 24 && t < 20000; t++) { const id = EFTD.G.place(cats % 10, Math.floor(rand() * 29), Math.floor(rand() * 17)); if (id > 0) cats++; }
  EFTD.set({roundCard: false}); EFTD.act("play");
});
