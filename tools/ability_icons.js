// Samples only, not in the game yet (28 Dec): the ability pictures for the left panel. They use the drawing functions of web/2/index.html.
// ten ability pictures, each in a 44 x 44 box around (0, 0)
function icon(k, X, Y, s) {
  ctx.save(); ctx.translate(X, Y); ctx.scale(s, s); ctx.lineCap = "round"; ctx.lineJoin = "round"; const keepU = U; U = 44; const TAU = Math.PI * 2, I = "#2C2C2A";
  const blob = (x, y, r, c, e) => ell(x, y, r, r, c, e || I, 1.6);
  const eyes = (x, y, d, r = 1.8) => { ell(x - d, y, r, r, I); ell(x + d, y, r, r, I); };
  const bloon = (x, y, r, c, face) => { poly([[x - 2.4, y + r * 1.3], [x + 2.4, y + r * 1.3], [x, y + r * 0.95]], c, I, 1); ell(x, y, r, r * 1.12, c, I, 1.5); ell(x - r * 0.35, y - r * 0.45, r * 0.2, r * 0.3, "rgba(255,255,255,0.7)");
    if (face === "scared") { ell(x - r * 0.33, y, r * 0.26, r * 0.32, "#fff", I, 0.7); ell(x + r * 0.33, y, r * 0.26, r * 0.32, "#fff", I, 0.7); ell(x - r * 0.33, y - r * 0.08, 0.9, 0.9, I); ell(x + r * 0.33, y - r * 0.08, 0.9, 0.9, I); ell(x, y + r * 0.6, r * 0.16, r * 0.24, I); }
    if (face === "asleep") { for (const d of [-1, 1]) { ctx.beginPath(); ctx.arc(x + d * r * 0.4, y - r * 0.02, r * 0.22, 0.2, Math.PI - 0.2); ctx.strokeStyle = I; ctx.lineWidth = 1.4; ctx.stroke(); } } };
  const say = (t, x, y, z, c = I, a = "center") => txt(t, x, y, z, c, a, true);
  if (k === 0) {   // a hairball bigger than the cat rolls over everything
    drawCat(-11, 7, 0.62, DART, [0, 0, 0]);
    blob(7, 3, 15, "#8A5A2C"); ctx.strokeStyle = "#5C3816"; ctx.lineWidth = 1.7; for (let i = 0; i < 6; i++) { ctx.beginPath(); ctx.arc(7 + Math.cos(i) * 3, 3 + Math.sin(i * 1.7) * 3, 4 + i * 1.7, i * 1.3, i * 1.3 + 2.6); ctx.stroke(); }
    for (let i = 0; i < 9; i++) { const a = i * TAU / 9; line(7 + Math.cos(a) * 14, 3 + Math.sin(a) * 14, 7 + Math.cos(a + 0.2) * 18, 3 + Math.sin(a + 0.2) * 18, "#5C3816", 1.7); }
    eyes(7, 1, 4.5, 2.2); ctx.beginPath(); ctx.arc(7, 5, 4, 0.2, Math.PI - 0.2); ctx.strokeStyle = I; ctx.lineWidth = 1.7; ctx.stroke();
    bloon(-13, -13, 5.2, "#E24B4A", "scared");
  } else if (k === 1) {   // a full moon pulls up a wave, and a bloon surfs away on it
    blob(11, -11, 8, "#FFF1B8", "#B8960B"); ell(8.5, -13, 1.7, 1.7, "#E8D48A"); ell(13.5, -9, 2.2, 2.2, "#E8D48A");
    ctx.beginPath(); ctx.moveTo(-21, 20); ctx.lineTo(-21, 2); ctx.bezierCurveTo(-20, -18, 4, -20, 6, -5); ctx.bezierCurveTo(1, -10, -6, -6, -3, 2); ctx.bezierCurveTo(0, 9, 12, 9, 21, 7); ctx.lineTo(21, 20); ctx.closePath(); ctx.fillStyle = "#4AA3DF"; ctx.fill(); ctx.strokeStyle = "#1F5F96"; ctx.lineWidth = 1.8; ctx.stroke();
    for (const [x, y, r] of [[5, -6, 2.6], [1, -9.5, 2.6], [-4, -12, 2.4]]) ell(x, y, r, r, "#fff", "#1F5F96", 0.8);
    ctx.beginPath(); ctx.moveTo(-16, 8); ctx.quadraticCurveTo(-9, 15, 0, 13); ctx.strokeStyle = "rgba(255,255,255,0.75)"; ctx.lineWidth = 1.8; ctx.stroke();
    ctx.save(); ctx.translate(12, 5); ctx.rotate(0.18); ell(0, 5, 9, 2.1, "#FCC4DC", I, 1.2); bloon(0, -3, 5.4, "#E24B4A", "scared"); ctx.restore();
  } else if (k === 2) {   // somebody said the word vet
    drawCat(-1, 7, 0.78, TACK, [0, 0, 0]);
    for (let i = 0; i < 9; i++) { const a = Math.PI * (1.05 + i * 0.1125); line(-1 + Math.cos(a) * 13, 5 + Math.sin(a) * 13, -1 + Math.cos(a) * 17.5, 5 + Math.sin(a) * 17.5, "#6B6B68", 2.4); }
    for (const d of [-5, 3.4]) { ell(-1 + d, 3.5, 4, 4.8, "#fff", I, 1.2); ell(-1 + d, 3.5, 1.1, 1.1, I); }
    rbox(-1, -21, 22, 13.5, 6, "#FFFFFF", I, 1.6); poly([[5, -8.4], [11, -8.4], [4, -3.5]], "#FFFFFF", null); line(5, -7.7, 4, -3.5, I, 1.5); line(4, -3.5, 10.5, -7.7, I, 1.5); say("VET", 10, -14.2, 9.5, "#D6322F");
  } else if (k === 3) {   // a tuna the size of a bus, and the blimp has just seen its shadow
    ell(0, 19.5, 17, 2.6, "rgba(0,0,0,0.18)");
    ctx.save(); ctx.translate(1, -8); ctx.rotate(0.5); poly([[-13, 0], [-21, -8], [-19, 0], [-21, 8]], "#3F6F9C", I, 1.5); ell(1, 0, 15.5, 8.4, "#5F9CCB", I, 1.7); ctx.beginPath(); ctx.ellipse(1, 2.2, 13.6, 5.6, 0, 0.1, Math.PI - 0.1); ctx.fillStyle = "#DCEBF5"; ctx.fill(); poly([[-3, -8], [4, -8], [-3, -13]], "#3F6F9C", I, 1.3); ell(10, -1.6, 2.2, 2.2, "#fff", I, 0.9); ell(10.4, -1.4, 1, 1, I); line(13, 3, 10, 3.6, I, 1.2); ctx.restore();
    for (const x of [-17, -11]) line(x, -20, x + 2.5, -14, "#8AA0B0", 1.5);
    bloon(5, 13, 6, "#E24B4A", "scared"); line(15, 9, 18, 6, I, 1.3); line(16, 13, 20, 12, I, 1.3);
  } else if (k === 4) {   // the pop-up nobody reads
    rbox(-20.5, -17, 41, 34, 5, "#FFFFFF", I, 1.8); rbox(-20.5, -17, 41, 8, 5, "#518F97", I, 1.8); for (let i = 0; i < 3; i++) ell(-16 + i * 4.5, -13, 1.4, 1.4, "#fff");
    drawCat(-8.5, 1.5, 0.6, SNIPER, [0, 0, 0]);
    for (const [y, w] of [[-5, 14], [-1, 10]]) line(4.5, y, 2 + w, y, "#A9B0A4", 1.8); rbox(1.5, 3.5, 16, 9, 3, "#189349", null); say("YES", 9.5, 8, 7.4, "#fff"); 
    ctx.save(); ctx.translate(15, 13.5); poly([[0, 0], [0, 9], [2.3, 7], [4, 10.6], [5.8, 9.8], [4.2, 6.3], [7, 6]], "#fff", I, 1.2); ctx.restore();
  } else if (k === 5) {   // happy hour: a heart with a little umbrella, on the house
    line(0, 8, 0, 17, I, 2); ell(0, 18, 8, 2.1, "#DCEBF5", I, 1.3); poly([[-16, -8], [16, -8], [0, 10]], "#EAF6FB", I, 1.8); poly([[-12.6, -4.5], [12.6, -4.5], [0, 9]], "#FCC4DC");
    poly(heartPts(-1, -5, 9.5), "#E8447A", I, 1.5); ell(-5, -9, 2, 2.6, "rgba(255,255,255,0.75)");
    line(5, -2, 14, -17, "#9A6A3E", 1.7); ctx.beginPath(); ctx.moveTo(5, -16.5); ctx.quadraticCurveTo(12, -24, 21, -11); ctx.closePath(); ctx.fillStyle = "#189349"; ctx.fill(); ctx.strokeStyle = I; ctx.lineWidth = 1.4; ctx.stroke(); line(13.6, -15.6, 13, -19.6, "#C4FCE4", 1.3);
    blob(-14, -14, 6.6, "#FFD84A"); say("9", -14, -14, 10);
  } else if (k === 6) {   // aftercare: tucked in, with a cocoa
    rbox(-20, -14, 5, 32, 2, "#9A6A3E", I, 1.5); rbox(-16, 4, 36, 10, 2, "#C98B4E", I, 1.5); rbox(15.5, 0, 4.5, 18, 2, "#9A6A3E", I, 1.5); rbox(-15.5, -4, 13, 9, 4, "#FFFFFF", I, 1.4);
    bloon(-7, -4, 7.6, "#E24B4A", "asleep"); ctx.beginPath(); ctx.moveTo(-6, 9); ctx.bezierCurveTo(-4, -4, 12, -6, 16, 3); ctx.lineTo(16, 10); ctx.lineTo(-10, 10); ctx.quadraticCurveTo(-9, 4, -3, 1); ctx.fillStyle = "#FCC4DC"; ctx.fill(); ctx.strokeStyle = I; ctx.lineWidth = 1.5; ctx.stroke(); poly(heartPts(6, 4, 3), "#E8447A");
    say("z", 4, -11, 8, "#518F97"); say("z", 10, -16, 11, "#518F97");
  } else if (k === 7) {   // time itself, frozen
    for (const x of [-9, 0, 9]) poly([[x - 3.6, 13], [x + 3.6, 13], [x, 21.5]], "#BFE9FB", "#2F7FC4", 1.2);
    blob(0, 0, 16.5, "#8CCBF5", "#1F5F96"); blob(0, 0, 13, "#FFFFFF", "#1F5F96"); for (let i = 0; i < 12; i += 3) { const a = i * TAU / 12; line(Math.cos(a) * 10, Math.sin(a) * 10, Math.cos(a) * 12, Math.sin(a) * 12, I, 1.7); }
    for (const [a, l, w] of [[-Math.PI / 2, 9, 2], [0.5, 6, 2.4]]) line(0, 0, Math.cos(a) * l, Math.sin(a) * l, I, w); ell(0, 0, 1.8, 1.8, I);
    ctx.beginPath(); ctx.moveTo(-17, -4); ctx.bezierCurveTo(-16, -22, 16, -22, 17, -4); ctx.quadraticCurveTo(13, -7, 11, -2); ctx.quadraticCurveTo(8, -9, 4, -6); ctx.quadraticCurveTo(0, -11, -5, -5); ctx.quadraticCurveTo(-9, -9, -11, -1); ctx.quadraticCurveTo(-13, -7, -17, -4); ctx.closePath(); ctx.fillStyle = "rgba(225,246,255,0.93)"; ctx.fill(); ctx.strokeStyle = "#2F7FC4"; ctx.lineWidth = 1.4; ctx.stroke();
    eyes(0, 3.5, 0, 0);
  } else if (k === 8) {   // black flames, so bring snacks
    const fl = (z, c, e) => { ctx.beginPath(); ctx.moveTo(0, 20); ctx.bezierCurveTo(-15 * z, 20, -15 * z, 6, -7 * z, 20 - 22 * z); ctx.bezierCurveTo(-6 * z, 20 - 13 * z, -1 * z, 20 - 13 * z, 0, 20 - 28 * z); ctx.bezierCurveTo(3 * z, 20 - 16 * z, 6 * z, 20 - 16 * z, 8 * z, 20 - 21 * z); ctx.bezierCurveTo(15 * z, 7, 15 * z, 20, 0, 20); ctx.closePath(); ctx.fillStyle = c; ctx.fill(); if (e) { ctx.strokeStyle = e; ctx.lineWidth = 1.6; ctx.stroke(); } };
    ctx.save(); ctx.translate(5, 0); fl(1, "#26202E", "#8E5BD0"); fl(0.55, "#6C3FB0"); eyes(0, 10, 3.4, 1.5); ctx.restore();
    line(-21, 4, 4, -13, "#9A6A3E", 2.1); for (const [x, y] of [[-7, -5.6], [2, -11.6]]) { ctx.save(); ctx.translate(x, y); ctx.rotate(-0.6); rbox(-4.6, -5, 9.2, 10, 3, "#FFFDF5", I, 1.4); rbox(-3.8, 1.8, 7.6, 2.6, 1.3, "#D9A05B", null); ctx.restore(); }
    ell(-19, 6, 5, 4.4, "#2C2C2A", "#6B6B68", 1.2);
  } else {   // a nap next to the sun, then it goes off
    for (let i = 0; i < 12; i++) { const a = i * TAU / 12; poly([[Math.cos(a - 0.17) * 13 + 4, Math.sin(a - 0.17) * 13 - 6], [Math.cos(a) * (i % 2 ? 17 : 20) + 4, Math.sin(a) * (i % 2 ? 17 : 20) - 6], [Math.cos(a + 0.17) * 13 + 4, Math.sin(a + 0.17) * 13 - 6]], "#F2A21E"); }
    ell(4, -6, 13, 13, "#FFD84A", "#D9820F", 1.6); poly([[-5, -10], [3, -10], [2, -4.6], [-3.6, -4.6]], I); poly([[5, -10], [13, -10], [11.6, -4.6], [6, -4.6]], I); line(-6, -9.8, 14, -9.8, I, 1.8); ctx.beginPath(); ctx.arc(4, -2, 4.4, 0.3, Math.PI - 0.3); ctx.strokeStyle = I; ctx.lineWidth = 1.7; ctx.stroke();
    ell(-4, 15, 14, 5.6, "#EBD9BE", I, 1.6); ell(-13, 11, 6.4, 5.6, "#EBD9BE", I, 1.6); poly([[-18, 8], [-16.4, 2.6], [-13.4, 6]], "#EBD9BE", I, 1.3); poly([[-12, 6], [-9.2, 2.8], [-8, 8]], "#EBD9BE", I, 1.3); for (const x of [-15.4, -10.8]) { ctx.beginPath(); ctx.arc(x, 10.6, 1.5, 0.1, Math.PI - 0.1); ctx.lineWidth = 1.2; ctx.stroke(); } ell(2, 13.6, 8, 4.6, "#7A3E9D", I, 1.3);
  }
  U = keepU; ctx.restore();
}
