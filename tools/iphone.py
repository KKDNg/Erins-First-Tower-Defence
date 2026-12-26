"""Pictures of the iPhone app for the owner, from the simulated iPhone's own screen (ios/test/results/, made by iphone-build.yml), with the grid and its numbers.
    python3 tools/iphone.py [folder]     first, game1, game2 and round (default folder /tmp/send/iphone)"""
import asyncio, io, json, os, sys
sys.path.insert(0, os.path.dirname(__file__))
import ruler
from PIL import Image
SRC = os.path.join(os.path.dirname(__file__), "..", "ios", "test", "results")

class Shot:
    """Stands in for a browser page in ruler.grab: a picture taken earlier, and where the grid was in it."""
    def __init__(self, name):
        *self.where, w, h = json.load(open(f"{SRC}/{name}.txt"))
        im = Image.open(f"{SRC}/{name}.jpg").convert("RGB")
        self.im = im.rotate(90, expand=True) if im.height > im.width else im   # the simulator's picture is upright; the game is on its side
        self.viewport_size = {"width": w, "height": h}
    async def evaluate(self, _): return self.where
    async def screenshot(self):
        b = io.BytesIO(); self.im.save(b, "PNG"); return b.getvalue()

out = sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/iphone"
os.makedirs(out, exist_ok=True)
for name in ("first", "game1", "game2", "round"):
    asyncio.run(ruler.grab(Shot(name))).save(f"{out}/iphone-{name}.png")
print("pictures in", out)
