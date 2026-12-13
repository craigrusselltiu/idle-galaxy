"""Pilots for testing the Frontier: each connects, then circles a point while syncing.

    python tools/frontier/bots.py ADDRESS [--server 127.0.0.1:7777] [--seconds 600]

ADDRESS is a planet the bots circle (its saved place gives the position). One bot circles
close, inside the system; one sweeps wide, out among the stars. The close one claims a
neighbouring planet if it can.
"""

import argparse
import json
import math
import socket
import threading
import time


def session(server, callsign):
    host, port = server.split(":")
    s = socket.create_connection((host, int(port)), timeout=5)
    f = s.makefile("rwb")
    n = [0]

    def ask(body):
        n[0] += 1
        f.write((json.dumps({"id": n[0], "body": body}) + "\n").encode())
        f.flush()
        return json.loads(f.readline())["body"]

    ask({"Hello": {"token": None, "callsign": callsign}})
    return ask


def fly(ask, centre, radius, period, at, seconds, claim=None):
    start = time.time()
    claimed = claim is None
    while time.time() - start < seconds:
        a = (time.time() - start) / period * math.tau
        pos = [centre[0] + radius * math.cos(a), centre[1] + radius * 0.15 * math.sin(a * 2), centre[2] + radius * math.sin(a)]
        ask({"Sync": {"pos": pos, "at": at, "since": 1 << 60}})
        if not claimed:
            print("claim", claim, ask({"Claim": {"addr": claim}}))
            claimed = True
        time.sleep(0.5)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("address")
    p.add_argument("--server", default="127.0.0.1:7777")
    p.add_argument("--seconds", type=float, default=600)
    a = p.parse_args()
    vega, nova = session(a.server, "Vega"), session(a.server, "Nova")
    world = vega({"Sync": {"pos": [0, 0, 0], "at": None, "since": 0}})["World"]
    place = next(p for p in world["places"] if p["addr"] == a.address)
    centre = place["pos"]
    star = a.address.rsplit("-", 1)[0]
    neighbour = star + "-1"
    au = 1.495978707e11 / 9.4607304725808e18
    bots = [
        threading.Thread(target=fly, args=(vega, centre, 0.25 * au, 40, a.address, a.seconds, neighbour)),
        threading.Thread(target=fly, args=(nova, centre, 0.6, 90, star, a.seconds)),
    ]
    for b in bots:
        b.start()
    for b in bots:
        b.join()


if __name__ == "__main__":
    main()
