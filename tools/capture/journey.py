"""Drive the game with scripted input on a hidden desktop and capture frames along the way.

    python tools/capture/journey.py script.json

A script is a JSON list of steps:
    ["point", x, y]        pointer at (x, y) in interface units (1920 x 1080 view)
    ["wheel", lines]       one wheel event
    ["down"], ["up"]       press or let go of the left button, for a drag
    ["click"]              left button down and up
    ["key", "Enter"]       press and release a key
    ["type", "words"]      commit text, as a keyboard would
    ["wait", frames]       advance this many 60 Hz frames
    ["shot", "path.png"]   save the current frame
    ["env", "NAME=VALUE"]  (first steps only) environment for the game
The game starts paused at its first frame, muted, with GALAXY_CAM and friends if given.
"""

import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FOWLR = ROOT / "fowlr" / "target" / "debug" / "fowlr.exe"
TMP = Path("G:/cosmos-work/tmp")
UI_LAYER = 30
PORT = 47322


def ctl(*args, stdin=None, timeout=120):
    return subprocess.run([str(FOWLR), "ctl", *args, "--connect", str(PORT)], capture_output=True, timeout=timeout, input=stdin)


def main():
    steps = json.loads(Path(sys.argv[1]).read_text())
    env = dict(os.environ)
    env.update(TEMP=str(TMP), TMP=str(TMP), TMPDIR=str(TMP), GALAXY_MUTE="1", GALAXY_SCRIPTED="1")
    while steps and steps[0][0] == "env":
        k, v = steps.pop(0)[1].split("=", 1)
        env[k] = v
    log = open(TMP / "journey-game.log", "wb")
    game = subprocess.Popen(
        [sys.executable, str(ROOT / "tools/capture/hidden.py"), "--timeout", "1800", "--cwd", str(ROOT), "--",
         str(FOWLR), "dev", ".", "--control", str(PORT), "--paused"],
        env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        start = time.time()
        while True:
            if game.poll() is not None:
                print("game exited early")
                return 1
            try:
                r = ctl("discover", timeout=5)
                if r.returncode == 0:
                    break
            except subprocess.TimeoutExpired:
                pass
            if time.time() - start > 900:
                print("timed out")
                return 1
            time.sleep(1)
        info = json.loads(r.stdout)
        session, schema, next_id = info["session"], info["schema"], info["next_id"]
        frames = []
        last = None

        def flush():
            nonlocal frames, next_id, last
            # A replay takes at most 240 frames, so longer stretches go in turns.
            for start in range(0, len(frames), 240):
                with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, dir=TMP) as f:
                    json.dump(frames[start:start + 240], f)
                    name = f.name
                r = ctl("replay", "--session", session, "--schema", schema, "--id", str(next_id), "--file", name, timeout=600)
                os.unlink(name)
                if r.returncode != 0:
                    print("replay failed:", r.stdout.decode()[-800:], r.stderr.decode()[-800:])
                    raise SystemExit(1)
                last = next_id
                next_id += 1
            frames = []

        pending = []
        for step in steps:
            op = step[0]
            if op == "point":
                pending.append({"op": "pointer", "layer": UI_LAYER, "x": step[1], "y": step[2]})
            elif op == "wheel":
                pending.append({"op": "wheel", "lines": step[1], "pixels": 0})
            elif op == "click":
                frames.append({"dt_us": 16667, "events": pending + [{"op": "button", "button": "left", "down": True}]})
                pending = []
                frames.append({"dt_us": 16667, "events": [{"op": "button", "button": "left", "down": False}]})
            elif op in ("down", "up"):
                frames.append({"dt_us": 16667, "events": pending + [{"op": "button", "button": "left", "down": op == "down"}]})
                pending = []
            elif op == "key":
                frames.append({"dt_us": 16667, "events": pending + [{"op": "key", "key": step[1], "down": True}]})
                pending = []
                frames.append({"dt_us": 16667, "events": [{"op": "key", "key": step[1], "down": False}]})
            elif op == "type":
                frames.append({"dt_us": 16667, "events": pending + [{"op": "text", "text": step[1]}]})
                pending = []
            elif op == "wait":
                for i in range(step[1]):
                    frames.append({"dt_us": 16667, "events": pending if i == 0 else []})
                pending = []
            elif op == "shot":
                if pending:
                    frames.append({"dt_us": 16667, "events": pending})
                    pending = []
                frames.append({"dt_us": 16667})
                flush()
                r = ctl("screenshot", "--session", session, "--scenario", str(last), timeout=120)
                Path(step[1]).write_bytes(r.stdout)
                print("saved", step[1], len(r.stdout))
        r = ctl("log")
        print(r.stdout.decode(errors="replace")[-3000:])
        return 0
    finally:
        game.terminate()
        game.wait(timeout=30)


if __name__ == "__main__":
    sys.exit(main())
