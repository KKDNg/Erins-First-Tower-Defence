#!/usr/bin/env python3
"""The sound of every round with a property (Camo, Fortified, Lightning, Regrow) in one file, in order, with a list of times. Also checks that Play starts each one exactly once.
    python3 tools/sounds.py [OUT.mp3]      (default "/tmp/send/Special Round Sounds.mp3"; needs ffmpeg)
    python3 tools/sounds.py OUT.mp3 lightning,camo      only these sounds"""
import asyncio, base64, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
import numpy as np
from playwright.async_api import async_playwright
RENDER = """async n => { await armourReady; const L = typeof n === 'string' ? [[n, 0]] : roundSounds(n); if (!L.length) return null; const au = new OfflineAudioContext(1, 44100 * 7, 44100);
  schedule(au, au.destination, L, 0.03); const b = new Uint8Array((await au.startRendering()).getChannelData(0).buffer); let s = ''; for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192)); return [L.map(x => x[0]).join(' + '), btoa(s)]; }"""
async def main(out):
    port = shots.serve(); parts = []; at = 0.0
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox", "--autoplay-policy=no-user-gesture-required"]); pg = await b.new_page(); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD"); rate = 44100
        for n in (sys.argv[2].split(',') if len(sys.argv) > 2 else range(1, 101)):
            r = await pg.evaluate(RENDER, n)
            if not r: continue
            x = np.frombuffer(base64.b64decode(r[1]), np.float32); loud = np.abs(x) > 0.002; end = int(np.nonzero(loud)[0][-1]) + 1 if loud.any() else 0
            x = x[:end]; peak = float(np.abs(x).max()) if end else 0; w = x[:end // 2205 * 2205].reshape(-1, 2205); rms = float(np.sqrt((w ** 2).mean(1)).max()) if len(w) else 0
            print(f"{int(at // 60)}:{at % 60:04.1f}  round {n!s:>3}  {r[0]:22} {end / rate:.1f} s  peak {peak:.2f}  loudest {rms:.3f}{'  CHECK' if not 0.1 < peak < 0.9 or rms < 0.03 else ''}")
            parts += [x, np.zeros(int(rate * 0.9), np.float32)]; at += end / rate + 0.9
        # in the game: Play starts it once, changing the speed doesn't play it again, an ordinary round and the sound switch are silent
        print("in the game:", await pg.evaluate("""() => { let made = 0; const real = playRound; const res = []; for (const [n, snd] of [[24, 1], [39, 1], [50, 1], [100, 1], [24, 0]]) { EFTD.startGame('EFTD2|' + (n - 1) + '|900000|2323|'); prefs.sound = !!snd; themeOut = null; EFTD.act('play'); const a = themeOut; EFTD.act('play'); EFTD.act('play'); res.push([n, snd, !!a, a === themeOut]); } prefs.sound = true; return JSON.stringify(res); }"""))
        await b.close()
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True); raw = np.concatenate(parts).astype(np.float32).tobytes()
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "f32le", "-ar", "44100", "-ac", "1", "-i", "-", "-b:a", "128k", out], input=raw, check=True)
asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/Special Round Sounds.mp3"))
