"""Run the game on a hidden desktop and report its frame rate at a few places.

    python tools/capture/perf.py [GALAXY_GOTO spec]...     e.g. galaxy cluster system home home,0.15

Every run is a new game with the home world fully built (GALAXY_STAGE=1).

Each place runs for a few seconds while the engine's own frame time is sampled.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(os.environ.get("GALAXY_ROOT") or Path(__file__).resolve().parents[2])
FOWLR = Path(__file__).resolve().parents[2] / "fowlr" / "target" / "debug" / "fowlr.exe"
TMP = Path("G:/cosmos-work/tmp")
PORT = 47323


def ctl(*args, timeout=30):
    return subprocess.run([str(FOWLR), "ctl", *args, "--connect", str(PORT)], capture_output=True, timeout=timeout)


def measure(spec):
    env = dict(os.environ)
    env.update(TEMP=str(TMP), TMP=str(TMP), TMPDIR=str(TMP), GALAXY_MUTE="1")
    env.update(GALAXY_GOTO=spec.split("@")[0], GALAXY_STAGE="1", GALAXY_FRESH="1", GALAXY_SEED="7", GALAXY_DATA=str(TMP / "perf-data"))
    for extra in spec.split("@")[1:]:
        env[extra.split("=")[0]] = extra.split("=")[-1]
    log = open(TMP / "perf-game.log", "wb")
    game = subprocess.Popen(
        [sys.executable, str(Path(__file__).resolve().parent / "hidden.py"), "--timeout", "600", "--cwd", str(ROOT), "--",
         str(FOWLR), "dev", ".", "--control", str(PORT)],
        env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        start = time.time()
        while ctl_ok() is False:
            if game.poll() is not None or time.time() - start > 900:
                return "did not start"
            time.sleep(1)
        time.sleep(5)
        ms = []
        for _ in range(60):
            ms.append(json.loads(ctl("status").stdout).get("frame_ms") or 0.0)
            time.sleep(0.1)
        ms.sort()
        # The machine is in use while this runs; the median frame is the honest figure.
        return f"median {ms[30]:.1f} ms, best quarter {ms[15]:.1f} ms, worst quarter {ms[45]:.1f} ms"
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
