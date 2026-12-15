"""Synthesise every sound in the game from scratch and encode it to assets/sounds/*.ogg.

    python tools/sfx/make.py

Needs numpy and ffmpeg (with libvorbis). The ambient beds are built in the frequency domain
from whole numbers of cycles per loop, so they loop without a seam.
"""

import subprocess
import tempfile
import wave
from pathlib import Path

import numpy as np

RATE = 44100
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "sounds"
RNG = np.random.default_rng(0xC05305)


def save(name, stereo, quality=5):
    """Writes a float stereo signal (2, n) in -1..1 to assets/sounds/name.ogg."""
    stereo = np.asarray(stereo, dtype=np.float64)
    peak = np.max(np.abs(stereo))
    if peak > 0.98:
        stereo = stereo * (0.98 / peak)
    pcm = (np.clip(stereo.T, -1, 1) * 32767).astype("<i2")
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir="G:/cosmos-work/tmp") as tmp:
        wav = Path(tmp) / f"{name}.wav"
        with wave.open(str(wav), "wb") as w:
            w.setnchannels(2)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(pcm.tobytes())
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis", "-q:a", str(quality),
                        str(OUT / f"{name}.ogg")], check=True)
    print(f"{name}.ogg  {stereo.shape[1] / RATE:.1f} s")


def t_axis(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def env(t, attack, decay):
    """Attack then exponential decay."""
    a = np.clip(t / max(attack, 1e-4), 0, 1)
    return a * np.exp(-np.maximum(t - attack, 0) / decay)


def pan(mono, p):
    """Equal-power pan, p in -1..1."""
    a = (p + 1) * np.pi / 4
    return np.stack([mono * np.cos(a), mono * np.sin(a)])


# ---------------------------------------------------------------- loops (frequency domain)

def loop_bed(seconds, partials, noise_bands, shimmer):
    """A seamless stereo loop. `partials`: (hz, amp, wobble) sine voices, each nudged to a whole
    number of cycles per loop with a slow periodic swell. `noise_bands`: (lo, hi, amp) filtered
    noise, shaped in the spectrum. `shimmer`: (count, lo, hi, amp) sparse high glints."""
    n = int(seconds * RATE)
    t = np.arange(n) / RATE
    out = np.zeros((2, n))
    for hz, amp, wobble in partials:
        for side in range(2):
            # Each side slightly detuned: a slow beating that widens the image.
            cycles = round((hz * (1 + (side - 0.5) * 0.0016)) * seconds)
            phase = RNG.uniform(0, 2 * np.pi)
            swell_k = RNG.integers(1, 4)
            swell = 1 - wobble + wobble * (0.5 + 0.5 * np.sin(2 * np.pi * swell_k * t / seconds + RNG.uniform(0, 6.28)))
            out[side] += amp * swell * np.sin(2 * np.pi * cycles * t / seconds + phase)
    freqs = np.fft.rfftfreq(n, 1 / RATE)
    for lo, hi, amp in noise_bands:
        for side in range(2):
            spec = (RNG.normal(size=freqs.size) + 1j * RNG.normal(size=freqs.size))
            shape = np.exp(-0.5 * ((np.log(np.maximum(freqs, 1)) - np.log(np.sqrt(lo * hi))) / (0.5 * np.log(hi / lo))) ** 2)
            sig = np.fft.irfft(spec * shape, n)
            sig /= np.max(np.abs(sig)) + 1e-9
            # A slow periodic breath through the band.
            k = RNG.integers(1, 3)
            breath = 0.55 + 0.45 * np.sin(2 * np.pi * k * t / seconds + side * 0.9)
            out[side] += amp * sig * breath
    count, lo, hi, amp = shimmer
    for _ in range(count):
        hz = np.exp(RNG.uniform(np.log(lo), np.log(hi)))
        cycles = round(hz * seconds)
        centre = RNG.uniform(0, seconds)
        width = RNG.uniform(1.5, 5.0)
        # Circular distance, so a glint near the end wraps to the start.
        d = np.abs(((t - centre + seconds / 2) % seconds) - seconds / 2)
        g = np.exp(-0.5 * (d / width) ** 2)
        tone = amp * g * np.sin(2 * np.pi * cycles * t / seconds + RNG.uniform(0, 6.28))
        out += pan(tone, RNG.uniform(-0.8, 0.8))
    return out


def ambient_space():
    # Vast and airy: an open fifth low down, a high wash, far-off glints.
    root = 43.65  # F1
    partials = [(root, 0.16, 0.3), (root * 1.5, 0.11, 0.5), (root * 2, 0.09, 0.4), (root * 3, 0.05, 0.7),
                (root * 4.49, 0.03, 0.8), (root * 6, 0.02, 0.9), (root * 0.5, 0.12, 0.2)]
    noise = [(80, 260, 0.06), (1800, 7000, 0.007)]
    return loop_bed(64, partials, noise, (26, 900, 3200, 0.018))


def ambient_system():
    # Warmer and closer: a suspended chord with a slow heartbeat of the star in the low end.
    root = 55.0  # A1
    partials = [(root, 0.15, 0.25), (root * 1.5, 0.08, 0.5), (root * 2, 0.08, 0.35), (root * 2.67, 0.05, 0.7),
                (root * 3, 0.05, 0.6), (root * 4, 0.035, 0.8), (root * 5.33, 0.02, 0.9)]
    noise = [(60, 180, 0.07), (400, 1400, 0.02), (3000, 9000, 0.004)]
    bed = loop_bed(64, partials, noise, (14, 600, 2400, 0.02))
    # Heartbeat: a soft low thump twice every four seconds, whole cycles per loop.
    t = t_axis(64)
    beat = np.zeros_like(t)
    for start in np.arange(0, 64, 4.0):
        for off, amp in [(0.0, 1.0), (0.32, 0.6)]:
            tt = t - start - off
            m = (tt >= 0) & (tt < 1.2)
            beat[m] += amp * np.sin(2 * np.pi * 42 * tt[m]) * env(tt[m], 0.02, 0.18)
    return bed + pan(beat * 0.12, 0)


# ---------------------------------------------------------------- interface sounds

def hover():
    t = t_axis(0.09)
    s = np.sin(2 * np.pi * 2600 * t) * env(t, 0.002, 0.012) * 0.25
    s += np.sin(2 * np.pi * 5200 * t) * env(t, 0.001, 0.006) * 0.06
    return pan(s, 0)


def bell(t, hz, ratio=3.5, index=2.0, decay=1.2):
    """A small FM bell."""
    mod = index * np.exp(-t / (decay * 0.4)) * np.sin(2 * np.pi * hz * ratio * t)
    return np.sin(2 * np.pi * hz * t + mod) * env(t, 0.003, decay)


def select():
    t = t_axis(1.4)
    a = bell(t, 1318.5, 2.0, 1.4, 0.5) * 0.22
    b = np.zeros_like(t)
    d = int(0.07 * RATE)
    b[d:] = bell(t[: t.size - d], 1975.5, 2.0, 1.2, 0.6) * 0.16
    return pan(a, -0.25) + pan(b, 0.25)


def back():
    t = t_axis(0.45)
    hz = 900 * np.exp(-t * 2.2)
    phase = 2 * np.pi * np.cumsum(hz) / RATE
    s = np.sin(phase) * env(t, 0.004, 0.09) * 0.2
    return pan(s, 0)


def travel():
    # A rising rush of filtered noise over a swelling sub, three seconds.
    secs = 3.2
    t = t_axis(secs)
    n = t.size
    noise = RNG.normal(size=n)
    # Sweep a resonant band upward by filtering short overlapping frames in the spectrum.
    frame, hop = 2048, 512
    out = np.zeros(n + frame)
    win = np.hanning(frame)
    freqs = np.fft.rfftfreq(frame, 1 / RATE)
    for start in range(0, n - frame, hop):
        x = start / n
        centre = 180 * (40 ** (x ** 1.4))
        shape = np.exp(-0.5 * ((np.log(np.maximum(freqs, 1)) - np.log(centre)) / 0.55) ** 2)
        seg = np.fft.irfft(np.fft.rfft(noise[start:start + frame] * win) * shape, frame)
        out[start:start + frame] += seg * win
    rush = out[:n]
    rush /= np.max(np.abs(rush)) + 1e-9
    shape = np.sin(np.pi * np.clip(t / secs, 0, 1)) ** 1.5
    sub_hz = 38 + 30 * (t / secs) ** 2
    sub = np.sin(2 * np.pi * np.cumsum(sub_hz) / RATE) * np.sin(np.pi * np.clip(t / secs, 0, 1)) * 0.3
    left = rush * shape * 0.32 + sub
    right = np.roll(rush, 220) * shape * 0.32 + sub
    return np.stack([left, right])


def arrive():
    # A soft blooming chord with a sparkle on top.
    t = t_axis(3.0)
    chord = [261.6, 329.6, 392.0, 523.3, 659.3]
    s = np.zeros((2, t.size))
    for i, hz in enumerate(chord):
        e = np.clip(t / 0.35, 0, 1) ** 2 * np.exp(-np.maximum(t - 0.35, 0) / 1.1)
        tone = (np.sin(2 * np.pi * hz * t) + 0.3 * np.sin(2 * np.pi * hz * 2 * t)) * e * 0.07
        s += pan(tone, -0.6 + 1.2 * i / (len(chord) - 1))
    for k in range(7):
        d = int((0.12 + 0.09 * k) * RATE)
        hz = [1568, 2093, 2637, 3136, 2349, 3520, 4186][k]
        g = np.zeros_like(t)
        g[d:] = bell(t[: t.size - d], hz, 2.0, 0.8, 0.35) * 0.05
        s += pan(g, RNG.uniform(-0.7, 0.7))
    return s


def claim():
    # A rising arpeggio that opens into a held fifth, with shimmer: a flag planted.
    t = t_axis(2.6)
    s = np.zeros((2, t.size))
    notes = [392.0, 493.9, 587.3, 784.0]
    for i, hz in enumerate(notes):
        d = int(0.09 * i * RATE)
        tt = t[: t.size - d]
        tone = (np.sin(2 * np.pi * hz * tt) + 0.35 * np.sin(2 * np.pi * hz * 2.001 * tt)) * env(tt, 0.01, 0.9 if i < 3 else 1.6)
        s[:, d:] += pan(tone * 0.1, -0.4 + 0.27 * i)
    pad = (np.sin(2 * np.pi * 196 * t) + np.sin(2 * np.pi * 293.7 * t)) * np.clip(t / 0.4, 0, 1) * np.exp(-np.maximum(t - 0.4, 0) / 1.2) * 0.06
    s += pan(pad, 0)
    for k in range(10):
        d = int((0.3 + 0.07 * k) * RATE)
        g = np.zeros_like(t)
        g[d:] = bell(t[: t.size - d], 2349 * 2 ** (k % 4 / 12), 2.0, 0.7, 0.25) * 0.035
        s += pan(g, RNG.uniform(-0.8, 0.8))
    return s


def collect():
    # Crystal ticks tumbling into a pile.
    t = t_axis(0.9)
    s = np.zeros((2, t.size))
    for k in range(9):
        d = int((0.012 * k + 0.004 * k * k) * RATE)
        hz = 1760 * 2 ** (RNG.integers(0, 8) / 12)
        g = np.zeros_like(t)
        g[d:] = bell(t[: t.size - d], hz, 3.0, 0.9, 0.09) * 0.17 * (1 - k / 12)
        s += pan(g, RNG.uniform(-0.6, 0.6))
    return s


def build():
    # A soft mechanical thunk and a servo chirp.
    t = t_axis(0.6)
    thunk = np.sin(2 * np.pi * (90 * np.exp(-t * 18) + 50) * t) * env(t, 0.002, 0.07) * 0.35
    hz = 600 + 900 * np.clip((t - 0.12) / 0.18, 0, 1)
    chirp = np.sin(2 * np.pi * np.cumsum(hz) / RATE) * np.where((t > 0.12) & (t < 0.32), 1.0, 0.0) * 0.05
    chirp *= np.sin(np.pi * np.clip((t - 0.12) / 0.2, 0, 1))
    return pan(thunk, 0) + pan(chirp, 0.3)


def discover():
    # A glittering upward sweep: first eyes on something.
    t = t_axis(1.8)
    s = np.zeros((2, t.size))
    for k in range(16):
        d = int(0.05 * k * RATE)
        hz = 880 * 2 ** (k * 2 / 12)
        g = np.zeros_like(t)
        g[d:] = bell(t[: t.size - d], min(hz, 7000), 2.0, 0.6, 0.3) * 0.05
        s += pan(g, -0.7 + 1.4 * k / 15)
    swell = np.sin(2 * np.pi * 523.3 * t) * np.sin(np.pi * np.clip(t / 1.8, 0, 1)) ** 2 * 0.05
    return s + pan(swell, 0)


def refused():
    t = t_axis(0.32)
    s = np.zeros_like(t)
    for start in (0.0, 0.13):
        tt = t - start
        m = tt >= 0
        s[m] += np.sign(np.sin(2 * np.pi * 150 * tt[m])) * env(tt[m], 0.004, 0.05) * 0.2
    # Soften the square wave.
    s = np.convolve(s, np.ones(24) / 24, mode="same")
    return pan(s, 0)


def ready():
    t = t_axis(1.2)
    a = bell(t, 1046.5, 2.0, 1.0, 0.45) * 0.14
    b = np.zeros_like(t)
    d = int(0.14 * RATE)
    b[d:] = bell(t[: t.size - d], 1568.0, 2.0, 1.0, 0.55) * 0.12
    return pan(a, -0.2) + pan(b, 0.2)


def laser():
    """A short falling zap."""
    t = t_axis(0.22)
    hz = 2400 * np.exp(-t * 16) + 260
    s = np.sin(2 * np.pi * np.cumsum(hz) / RATE) * env(t, 0.002, 0.05) * 0.3
    s += RNG.standard_normal(t.size) * env(t, 0.001, 0.012) * 0.08
    return pan(s, 0)


def drop():
    """A building set down: a weighty thud, two smaller bounces after it and a breath of dust."""
    t = t_axis(0.7)
    out = np.zeros(t.size)
    for at, gain, hz in [(0.0, 0.7, 84), (0.15, 0.3, 104), (0.26, 0.13, 124)]:
        u = np.maximum(t - at, 0)
        out += np.sin(2 * np.pi * (hz * np.exp(-u * 14) + 44) * u) * env(u, 0.002, 0.075) * gain * (t >= at)
    dust = RNG.standard_normal(t.size)
    for _ in range(2):
        dust = np.convolve(dust, np.ones(14) / 14, mode="same")
    dust *= env(t, 0.01, 0.13) * 0.5
    return pan(out, 0) + np.stack([dust, np.roll(dust, 211)]) * 0.6


def boom():
    """A thump with a tail of rubble."""
    t = t_axis(0.9)
    thump = np.sin(2 * np.pi * np.cumsum(120 * np.exp(-t * 9) + 38) / RATE) * env(t, 0.003, 0.16) * 0.6
    noise = RNG.standard_normal(t.size)
    # Low-passed noise: a running mean, twice.
    for _ in range(2):
        noise = np.convolve(noise, np.ones(48) / 48, mode="same")
    rubble = noise * env(t, 0.004, 0.22) * 1.6
    return pan(thump, 0) + np.stack([rubble, np.roll(rubble, 331)]) * 0.7


def alarm():
    """Two rising tones, twice: something is coming."""
    t = t_axis(1.1)
    s = np.zeros_like(t)
    for start in (0.0, 0.5):
        tt = t - start
        m = (tt >= 0) & (tt < 0.42)
        hz = 520 + 360 * np.clip(tt[m] / 0.4, 0, 1)
        tone = np.sin(2 * np.pi * np.cumsum(hz) / RATE)
        s[m] += (tone + 0.3 * np.sin(4 * np.pi * np.cumsum(hz) / RATE)) * np.sin(np.pi * tt[m] / 0.42) ** 0.5 * 0.16
    return pan(s, 0)


def launch():
    """Engines winding up and away."""
    t = t_axis(1.5)
    hz = 70 * np.exp(t * 1.5)
    roar = np.sin(2 * np.pi * np.cumsum(hz) / RATE) + 0.5 * np.sin(2 * np.pi * np.cumsum(hz * 1.5) / RATE)
    noise = np.convolve(RNG.standard_normal(t.size), np.ones(20) / 20, mode="same")
    shape = np.sin(np.pi * np.clip(t / 1.5, 0, 1)) ** 1.5
    s = (roar * 0.14 + noise * 0.5) * shape
    return np.stack([s * (1 - t / 1.5 * 0.6), s * (0.4 + t / 1.5 * 0.6)])


def victory():
    """A rising fanfare of bells."""
    t = t_axis(2.4)
    s = np.zeros((2, t.size))
    for k, hz in enumerate((523.3, 659.3, 784.0, 1046.5, 1318.5)):
        d = int(k * 0.13 * RATE)
        g = np.zeros_like(t)
        g[d:] = bell(t[: t.size - d], hz, 2.0, 1.2, 0.9) * 0.13
        s += pan(g, -0.5 + 0.25 * k)
    return s


if __name__ == "__main__":
    for name, make in [("claim", claim), ("collect", collect), ("build", build), ("discover", discover),
                       ("refused", refused), ("ready", ready), ("laser", laser), ("boom", boom), ("drop", drop),
                       ("alarm", alarm), ("launch", launch), ("victory", victory)]:
        save(name, make())
    save("ambient_space", ambient_space(), quality=4)
    save("ambient_system", ambient_system(), quality=4)
    save("hover", hover())
    save("select", select())
    save("back", back())
    save("travel", travel())
    save("arrive", arrive())
