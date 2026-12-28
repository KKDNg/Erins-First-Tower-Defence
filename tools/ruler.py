"""Pictures for the owner: the layout grid with the game's own row and column numbers around the edge (his rule, 25 Dec).
A crop keeps the numbers it has in the game: a card cut out of columns 14-29 says 14 to 29.

    im = await ruler.grab(pg)                      the whole screen
    im = await ruler.grab(pg, (14, 3, 30, 20))     columns 14-29, rows 3-19 (left, top, right, bottom edge; halves are fine: 4.5)
Works on the first screen, game 1 (its own rows and columns) and game 2. Open the page without ?grid=1: the lines are drawn here."""
import io, math
from PIL import Image, ImageDraw, ImageFont
FONT = lambda s: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", s)
INK, LINE, EDGE = "#B3124F", (255, 0, 128, 80), "#FBE3EC"
# [x of column 1's left edge, width of a column, y of row 1's top edge, height of a row, columns, rows], in page pixels
WHERE = """() => {
  const m = document.querySelector("main"); if (m) { const r = m.getBoundingClientRect(); return [r.left, r.width / 33, r.top, r.height / 20, 33, 20]; }
  if (typeof onScreen === "function" && typeof gx === "function") { const L = typeof LEFT === "number" && SPAN > COLS ? LEFT : 0, a = onScreen(gx(-L), gy(0)), b = onScreen(gx(1 - L), gy(1)); return [a[0], b[0] - a[0], a[1], b[1] - a[1], SPAN, ROWS]; }
  if (inMenu) { const U = Math.min(innerWidth / 33, innerHeight / 20); return [innerWidth / 2 - 16.5 * U, U, innerHeight / 2 - 10 * U, U, 33, 20]; }   // its main menu has game 2's cells
  const r = cv.getBoundingClientRect(), k = r.width / W, u = rowH() * k; return [r.left + mapOX * k, u, r.top + rowY(0) * k, u, Math.floor((W - mapOX) / rowH() + 0.01), railRows()];
}"""
async def grab(pg, box=None, lines=True):
    x0, cw, y0, rh, cols, rows = await pg.evaluate(WHERE); size = pg.viewport_size
    im = Image.open(io.BytesIO(await pg.screenshot())).convert("RGB"); s = im.width / size["width"]; X = lambda c: (x0 + (c - 1) * cw) * s; Y = lambda r: (y0 + (r - 1) * rh) * s
    if lines:
        lay = Image.new("RGBA", im.size, (0, 0, 0, 0)); d = ImageDraw.Draw(lay); w = max(1, round(s * 0.8))
        for c in range(1, cols + 2): d.line((X(c), Y(1), X(c), Y(rows + 1)), fill=LINE, width=w)
        for r in range(1, rows + 2): d.line((X(1), Y(r), X(cols + 1), Y(r)), fill=LINE, width=w)
        im = Image.alpha_composite(im.convert("RGBA"), lay).convert("RGB")
    l, t, r, b = (0, 0, im.width, im.height) if box is None else (round(X(box[0])), round(Y(box[1])), round(X(box[2])), round(Y(box[3])))
    l, t, r, b = max(0, l), max(0, t), min(im.width, r), min(im.height, b); cell = min(cw, rh) * s; m = round(cell * 0.72); f = FONT(max(9, round(cell * 0.44)))
    out = Image.new("RGB", (r - l + m, b - t + m), EDGE); out.paste(im.crop((l, t, r, b)), (m, m)); d = ImageDraw.Draw(out)
    for n in range(1, cols + 1):
        x = X(n + 0.5) - l
        if -1 < x < r - l + 1: d.text((m + x, m / 2), str(n), font=f, fill=INK, anchor="mm")
        for e in (X(n) - l, X(n + 1) - l):
            if 0 <= e <= r - l: d.line((m + e, m * 0.75, m + e, m), fill=INK)
    for n in range(1, rows + 1):
        y = Y(n + 0.5) - t
        if -1 < y < b - t + 1: d.text((m / 2, m + y), str(n), font=f, fill=INK, anchor="mm")
        for e in (Y(n) - t, Y(n + 1) - t):
            if 0 <= e <= b - t: d.line((m * 0.75, m + e, m, m + e), fill=INK)
    return out
