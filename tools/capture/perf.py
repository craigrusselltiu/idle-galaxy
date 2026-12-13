"""Run the game on a hidden desktop and report its frame rate at a few places.

    python tools/capture/perf.py [COSMOS_GOTO spec | galaxy]...

Each place runs for a few seconds; the engine's own frame timing is sampled once a second.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FOWLR = ROOT / "fowlr" / "target" / "debug" / "fowlr.exe"
TMP = Path("G:/cosmos-work/tmp")
PORT = 47323


def ctl(*args, timeout=30):
    return subprocess.run([str(FOWLR), "ctl", *args, "--connect", str(PORT)], capture_output=True, timeout=timeout)


def measure(spec):
    env = dict(os.environ)
    env.update(TEMP=str(TMP), TMP=str(TMP), TMPDIR=str(TMP), COSMOS_MUTE="1")
    if spec != "galaxy":
        env["COSMOS_GOTO"] = spec
    log = open(TMP / "perf-game.log", "wb")
    game = subprocess.Popen(
        [sys.executable, str(ROOT / "tools/capture/hidden.py"), "--timeout", "600", "--cwd", str(ROOT), "--",
         str(FOWLR), "dev", ".", "--control", str(PORT)],
        env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        start = time.time()
        while ctl_ok() is False:
            if game.poll() is not None or time.time() - start > 900:
                return "did not start"
            time.sleep(1)
        time.sleep(4)
        samples = []
        for _ in range(6):
            s = json.loads(ctl("status").stdout)
            samples.append((s.get("fps"), s.get("frame_ms")))
            time.sleep(1)
        return samples
    finally:
        game.terminate()
        try:
            game.wait(timeout=30)
        except subprocess.TimeoutExpired:
            game.kill()


def ctl_ok():
    try:
        return ctl("discover", timeout=5).returncode == 0
    except subprocess.TimeoutExpired:
        return False


if __name__ == "__main__":
    for spec in sys.argv[1:] or ["galaxy"]:
        print(spec, measure(spec))
