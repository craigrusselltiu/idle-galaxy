"""Capture frames of the running game without touching the user's desktop.

    python tools/capture/shot.py [--wait S] [--port P] [--cam "yaw,pitch"] [--env NAME=VALUE] out.png [more.png ...]

Runs `fowlr dev .` on a hidden desktop (tools/capture/hidden.py), waits for its control port,
lets it settle for --wait seconds, saves one screenshot per output path (one second apart),
prints the game log, and ends the game. --env passes the capture hooks listed in src/lib.rs
(GALAXY_STAGE, GALAXY_GOTO, GALAXY_PHOTO); --cam sets GALAXY_CAM.
"""

import argparse
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FOWLR = ROOT / "fowlr" / "target" / "debug" / "fowlr.exe"
TMP = Path("G:/cosmos-work/tmp")


def ctl(port, *args, timeout=30):
    return subprocess.run(
        [str(FOWLR), "ctl", *args, "--connect", str(port)],
        capture_output=True,
        timeout=timeout,
    )


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--wait", type=float, default=4.0)
    p.add_argument("--port", type=int, default=47321)
    p.add_argument("--cam")
    p.add_argument("--timeout", type=float, default=900.0)
    p.add_argument("--env", action="append", default=[], help="NAME=VALUE for the game")
    p.add_argument("out", nargs="+")
    a = p.parse_args()

    env = dict(os.environ)
    env.update(TEMP=str(TMP), TMP=str(TMP), TMPDIR=str(TMP), GALAXY_MUTE="1")
    if a.cam:
        env["GALAXY_CAM"] = a.cam
    for item in a.env:
        k, v = item.split("=", 1)
        env[k] = v
    log = open(TMP / "shot-game.log", "wb")
    game = subprocess.Popen(
        [sys.executable, str(ROOT / "tools/capture/hidden.py"), "--timeout", str(a.timeout), "--cwd", str(ROOT), "--",
         str(FOWLR), "dev", ".", "--control", str(a.port)],
        env=env,
        stdout=log,
        stderr=subprocess.STDOUT,
    )
    try:
        start = time.time()
        while True:
            if game.poll() is not None:
                print("game exited early, code", game.returncode)
                return 1
            try:
                if ctl(a.port, "status", timeout=5).returncode == 0:
                    break
            except subprocess.TimeoutExpired:
                pass
            if time.time() - start > a.timeout:
                print("timed out waiting for the control port")
                return 1
            time.sleep(1.0)
        print(f"ready after {time.time() - start:.0f} s")
        time.sleep(a.wait)
        for i, out in enumerate(a.out):
            if i:
                time.sleep(1.0)
            r = ctl(a.port, "screenshot", timeout=60)
            if r.returncode != 0:
                print("screenshot failed:", r.stderr.decode(errors="replace")[-2000:])
                return 1
            Path(out).write_bytes(r.stdout)
            print("saved", out, len(r.stdout), "bytes;", r.stderr.decode(errors="replace").strip()[-300:])
        r = ctl(a.port, "log")
        print(r.stdout.decode(errors="replace")[-6000:])
        return 0
    finally:
        game.terminate()
        game.wait(timeout=30)


if __name__ == "__main__":
    sys.exit(main())
