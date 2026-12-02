#!/usr/bin/env python3
"""Makes some of the sounds in assets/sfx (those in SOUNDS below; the rest
were made otherwise, and this leaves them be):

    tools/sfx.py [-o DIR] [NAME...]

With no NAME, all of them. Each is built up out of layers (filtered noise,
struck things ringing, bubbles) from random numbers seeded by its name, so
it comes out the same every time; change a recipe and only its file
changes. Writes DIR/NAME.ogg (DIR: assets/sfx), one channel at 48 kHz, and
prints how long and how loud each is. Needs numpy, scipy and ffmpeg."""

import os
import subprocess
import sys
import zlib

import numpy as np
from scipy.signal import butter, fftconvolve, iirpeak, lfilter, sosfilt

SR = 48000


def secs(t):
    return int(round(t * SR))


def clock(n):
    return np.arange(n) / SR


def white(rng, n):
    return rng.standard_normal(n)


def lp(x, f, order=2):
    return sosfilt(butter(order, f, "low", fs=SR, output="sos"), x)


def hp(x, f, order=2):
    return sosfilt(butter(order, f, "high", fs=SR, output="sos"), x)


def bp(x, lo, hi, order=2):
    return sosfilt(butter(order, (lo, hi), "band", fs=SR, output="sos"), x)


def unit(x):
    """`x` at a peak of 1."""
    return x / (np.abs(x).max() + 1e-12)


def decay(n, tau, attack=0.0005):
    """Dying away over `tau` seconds, after coming up over `attack`."""
    t = clock(n)
    return np.minimum(1.0, t / attack) * np.exp(-t / tau)


def hump(n, rise, tau):
    """Swelling over `rise` seconds, then dying away over `tau`."""
    t = clock(n)
    return unit((1.0 - np.exp(-t / rise)) * np.exp(-t / tau))


def tone(n, f0, f1=None, tau=0.05):
    """A sine at `f0` Hz, sliding to `f1` over `tau` seconds."""
    t = clock(n)
    f = f0 if f1 is None else f1 + (f0 - f1) * np.exp(-t / tau)
    return np.sin(2 * np.pi * np.cumsum(np.full(n, f) if f1 is None else f) / SR)


def modes(n, parts, attack=0.0008):
    """Something struck, ringing: `parts` are (Hz, seconds to die away, how
    loud)."""
    t = clock(n)
    out = np.zeros(n)
    for f, tau, amp in parts:
        if f < 0.45 * SR:
            out += amp * np.exp(-t / tau) * np.sin(2 * np.pi * f * t)
    return out * np.minimum(1.0, t / attack)


def rough(rng, n, hz):
    """Unevenness to multiply a noise by: 0 to 1, changing about `hz` times
    a second."""
    return unit(np.abs(lp(white(rng, n + SR // 10), hz)[SR // 10:]))


def sweep_lp(x, cutoff):
    """`x` with what's above `cutoff` (Hz, one for each sample) taken off."""
    a = 1.0 - np.exp(-2 * np.pi * np.asarray(cutoff) / SR)
    y = np.empty(len(x))
    s1 = s2 = 0.0
    for i in range(len(x)):
        s1 += a[i] * (x[i] - s1)
        s2 += a[i] * (s1 - s2)
        y[i] = s2
    return y


def place(out, x, t, gain=1.0):
    """Adds `x` into `out`, starting `t` seconds in (what runs past the end
    is lost)."""
    i = secs(t)
    if i < len(out):
        m = min(len(x), len(out) - i)
        out[i:i + m] += gain * x[:m]


def sat(x, drive):
    """Pressed against a soft limit: denser, as loud things are."""
    return np.tanh(drive * unit(x)) / np.tanh(drive)


def room(rng, x, length, mix, lo=250, hi=5000):
    """A little of the place it's heard in: `x` with its echoes off things
    near by, over `length` seconds."""
    n = secs(length)
    echo = bp(white(rng, n), lo, hi) * np.exp(-clock(n) / (length / 4))
    echo[: secs(0.004)] = 0.0
    wet = fftconvolve(x, echo)[: len(x)]
    return unit(x) + mix * unit(wet)


def fade(x, tail=0.012):
    """`x` with its end brought down to nothing."""
    m = min(secs(tail), len(x))
    x = x.copy()
    x[-m:] *= np.linspace(1.0, 0.0, m)
    return x


def loop_noise(rng, n, shape):
    """Noise that goes round: `n` samples whose end runs into its start,
    `shape(Hz)` loud at each pitch."""
    spectrum = np.fft.rfft(white(rng, n)) * shape(np.fft.rfftfreq(n, 1 / SR))
    return unit(np.fft.irfft(spectrum, n))


def band(f, lo, hi, steep=2.0):
    """A shape for [`loop_noise`]: level from `lo` to `hi` Hz, falling away
    either side."""
    f = np.maximum(f, 1.0)
    return 1.0 / np.sqrt((1.0 + (lo / f) ** (2 * steep)) * (1.0 + (f / hi) ** (2 * steep)))


def peak_at(f, at, width, gain):
    """A shape for [`loop_noise`]: `gain` more at `at` Hz, `width` wide."""
    return 1.0 + gain * np.exp(-0.5 * ((f - at) / width) ** 2)


def bubble(f, rise, loud=1.0):
    """A bubble of air in water ringing at `f` Hz: the smaller, the higher
    and the sooner over; its pitch climbing by `rise` (a share of it) in the
    time it takes to die away, as it comes up."""
    tau = 1.0 / (np.pi * f * (0.014 + 1.1e-5 * f))
    n = secs(min(6 * tau, 0.4))
    t = clock(n)
    return loud * np.sin(2 * np.pi * f * (t + 0.5 * rise / tau * t * t)) * np.exp(-t / tau) * np.minimum(1.0, t * f / 1.5)


def log_uniform(rng, lo, hi):
    return lo * (hi / lo) ** rng.random()


def click(rng, lo, hi, tau):
    """A tick of noise between `lo` and `hi` Hz."""
    n = secs(6 * tau) + 16
    return bp(white(rng, n), lo, hi) * decay(n, tau, 0.0002)


# Creatures.


def chitter(rng, n, ticks, lo, hi, rate):
    """Hard little ticks, `ticks` of them, quickening (`rate` > 1) or slowing
    as they go, between `lo` and `hi` Hz: mandibles, claws on stone."""
    out = np.zeros(n)
    at, gap = 0.0, 0.5 * n / SR / ticks
    for k in range(ticks):
        tick = click(rng, lo * (0.8 + 0.4 * rng.random()), hi, 0.004)
        tick += 0.5 * modes(len(tick), [(log_uniform(rng, 1700, 3200), 0.006, 1.0)])
        place(out, tick, at, 0.6 + 0.4 * rng.random())
        at += gap
        gap /= rate
    return out


def stalker_target(rng):
    """A stalker that's seen someone: a dry rattle quickening into a hiss."""
    n = secs(0.8)
    out = chitter(rng, n, 16, 1400, 6500, 1.09)
    hiss = unit(bp(white(rng, n), 2600, 8500)) * hump(n, 0.25, 0.16) * (0.6 + 0.4 * rough(rng, n, 60))
    place(out, hiss[: secs(0.5)], 0.3, 0.55)
    out += 0.35 * tone(n, 150, 95, 0.3) * hump(n, 0.2, 0.2) * (0.5 + 0.5 * rough(rng, n, 45))
    return fade(room(rng, out, 0.08, 0.08), 0.05)


def stalker_hurt(rng):
    """A stalker hit: a short shriek, and its legs' clatter."""
    n = secs(0.38)
    shriek = tone(n, 1250, 720, 0.09) + 0.5 * tone(n, 1890, 1050, 0.08)
    out = shriek * hump(n, 0.008, 0.07) * (0.55 + 0.45 * rough(rng, n, 90))
    out += 0.5 * unit(bp(white(rng, n), 2200, 7500)) * hump(n, 0.006, 0.05)
    out += 0.5 * chitter(rng, n, 5, 1500, 6000, 0.85)
    return fade(sat(out, 1.3), 0.04)


# Water.


def splash(rng):
    """Someone going into water: the slap of it, the hollow they leave
    closing over (deep bubbles), the water thrown up coming back down
    (a wash, brighter at first), and drops after."""
    n = secs(1.3)
    t = clock(n)
    out = np.zeros(n)
    place(out, unit(bp(white(rng, n), 180, 3800)) * decay(n, 0.03, 0.002), 0.0, 1.3)
    place(out, tone(n, 95, 48, 0.05) * decay(n, 0.075, 0.004), 0.0, 0.45)
    wash = hp(sweep_lp(white(rng, n), 1100 + 6500 * np.exp(-t / 0.2)), 320)
    out += 0.55 * unit(wash * hump(n, 0.02, 0.26) * (0.45 + 0.55 * rough(rng, n, 28)))
    # (The hollow closing: a few big ones together, a moment after.)
    for _ in range(7):
        place(out, bubble(log_uniform(rng, 170, 480), rng.uniform(0.05, 0.25)), rng.uniform(0.09, 0.24), rng.uniform(0.25, 0.5))
    for _ in range(170):
        f = log_uniform(rng, 380, 5200)
        at = 0.015 + rng.exponential(0.17)
        place(out, bubble(f, rng.uniform(0.05, 0.4)), at, 0.3 * rng.random() ** 2 * (900 / f) ** 0.4)
    # (Drops coming down after, fewer and fewer.)
    for _ in range(34):
        at = rng.uniform(0.3, 1.15)
        f = log_uniform(rng, 900, 6500)
        place(out, bubble(f, rng.uniform(0.1, 0.5)), at, 0.16 * rng.random() * (1.25 - at))
    return fade(room(rng, out, 0.06, 0.06), 0.05)


def glob_splat(rng):
    """A glob of spit landing: a wet smack, and it squelching flat."""
    n = secs(0.42)
    t = clock(n)
    out = np.zeros(n)
    place(out, unit(bp(white(rng, n), 280, 3600)) * decay(n, 0.022, 0.001), 0.0, 1.0)
    squelch = sweep_lp(white(rng, n), 450 + 3200 * np.exp(-t / 0.07))
    out += 0.45 * unit(hp(squelch, 200) * hump(n, 0.008, 0.08) * (0.3 + 0.7 * rough(rng, n, 45)))
    for _ in range(45):
        f = log_uniform(rng, 240, 1900)
        place(out, bubble(f, rng.uniform(-0.15, 0.3)), rng.exponential(0.06), 0.35 * rng.random() ** 1.5 * (600 / f) ** 0.3)
    return fade(out, 0.03)


# Glass.

# How a pane's pieces ring: each higher part's pitch, as a multiple of its
# lowest.
PLATE = (1.0, 1.47, 2.09, 2.56, 3.39, 4.08, 5.3)


def shard(rng, f0, ring, n):
    """A piece of glass struck: ringing at `f0` Hz and above it, the lowest
    part for about `ring` seconds, with the tick of what struck it."""
    parts = []
    for k, ratio in enumerate(PLATE):
        f = f0 * ratio * (1.0 + 0.03 * rng.standard_normal())
        parts.append((f, ring * rng.uniform(0.6, 1.2) / ratio ** 0.9, rng.uniform(0.35, 1.0) / (k + 1) ** 0.6))
    x = modes(n, parts, 0.0003)
    tick = click(rng, 2500, 14000, 0.0012)
    x[: len(tick)] += 1.2 * tick[: len(x)] / (np.abs(tick).max() + 1e-12)
    return x


def glass_break(rng):
    """A pane breaking: the crack of it, its pieces ringing as they come
    apart, then falling and bouncing where they land."""
    n = secs(1.25)
    out = np.zeros(n)
    m = secs(0.45)
    # The blow: a crack, and the pane giving.
    place(out, unit(hp(white(rng, m), 1100)) * decay(m, 0.005, 0.0002), 0.0, 1.0)
    place(out, unit(bp(white(rng, m), 2200, 9500)) * decay(m, 0.03) * (0.4 + 0.6 * rough(rng, m, 300)), 0.0, 0.55)
    place(out, unit(bp(white(rng, m), 140, 650)) * decay(m, 0.022, 0.001), 0.0, 0.5)
    # Coming apart: most of the pieces within a tenth of a second.
    for _ in range(46):
        f0 = log_uniform(rng, 1300, 7200)
        place(out, shard(rng, f0, rng.uniform(0.03, 0.13), m), rng.exponential(0.038), 0.22 * rng.uniform(0.25, 1.0))
    # Falling: each piece lands, and bounces a few times, sooner and softer.
    for _ in range(15):
        at = 0.16 + rng.exponential(0.2)
        f0 = log_uniform(rng, 1900, 9000)
        loud = 0.2 * rng.uniform(0.3, 1.0) * np.exp(-at / 0.6)
        gap = rng.uniform(0.05, 0.13)
        ring = rng.uniform(0.02, 0.08)
        for _ in range(rng.integers(1, 5)):
            place(out, shard(rng, f0 * rng.uniform(0.96, 1.04), ring, m), at, loud)
            at += gap
            gap *= rng.uniform(0.45, 0.65)
            loud *= 0.55
    # The dust of it: fine bits, a hiss of ticks.
    grit = np.zeros(n)
    for _ in range(260):
        place(grit, click(rng, 5000, 16000, 0.0006), 0.01 + rng.exponential(0.16), rng.random() ** 2)
    out += 0.16 * unit(grit)
    return fade(room(rng, out, 0.07, 0.07, 800, 9000), 0.04)


# Wood.

CRATE = ((105, 0.06, 0.6), (178, 0.05, 0.8), (296, 0.035, 0.8), (455, 0.022, 0.6), (690, 0.014, 0.45), (1040, 0.009, 0.3), (1600, 0.006, 0.2))


def knock(rng, n, pitch=1.0, hard=0.5):
    """A wooden box knocked: its boards' ring, `pitch` times as high, and
    the tick of the blow."""
    x = modes(n, [(f * pitch * rng.uniform(0.97, 1.03), tau / pitch ** 0.5, amp) for f, tau, amp in CRATE])
    tick = unit(lp(white(rng, n), 3500)) * decay(n, 0.004, 0.0003)
    return unit(x) + hard * tick


def crate_thud(rng):
    """Something wooden landing, or knocked."""
    n = secs(0.26)
    out = knock(rng, n) + 0.35 * tone(n, 80, 55, 0.03) * decay(n, 0.05, 0.002)
    return fade(out, 0.03)


def crate_break(rng):
    """A crate broken: the blow, its boards cracking and splintering apart,
    and the bits of it clattering down."""
    n = secs(0.85)
    out = np.zeros(n)
    m = secs(0.3)
    place(out, knock(rng, m, 0.8, 0.9), 0.0, 1.0)
    place(out, tone(m, 85, 50, 0.04) * decay(m, 0.07, 0.002), 0.0, 0.8)
    place(out, unit(bp(white(rng, m), 500, 5000)) * decay(m, 0.02), 0.0, 0.7)
    # Splintering: cracks, thick at first.
    for _ in range(26):
        at = 0.012 + rng.exponential(0.09)
        loud = rng.uniform(0.2, 0.75) * np.exp(-at / 0.25)
        place(out, unit(click(rng, 700, 6000, rng.uniform(0.001, 0.004))), at, loud)
        f = log_uniform(rng, 350, 1700)
        place(out, modes(m, [(f, 0.012, 1.0), (f * 2.3, 0.007, 0.5)]), at, 0.5 * loud)
    # The boards coming down.
    for _ in range(8):
        at = rng.uniform(0.22, 0.68)
        place(out, knock(rng, m, rng.uniform(1.2, 2.6), 0.6), at, rng.uniform(0.12, 0.3) * (1.0 - at))
    return fade(room(rng, sat(out, 1.6), 0.06, 0.06), 0.04)


def struck(rng, n, parts, tick, thump=0.0, spread=0.03):
    """Something solid knocked: what it rings with (`parts`), the tick of
    the blow (between which Hz, seconds, how loud) and the weight of it
    landing (`thump`)."""
    x = unit(modes(n, [(f * (1.0 + spread * rng.standard_normal()), tau, amp) for f, tau, amp in parts], 0.0004))
    x += tick[3] * unit(bp(white(rng, n), tick[0], tick[1])) * decay(n, tick[2], 0.0002)
    return x + thump * tone(n, 78, 50, 0.03) * decay(n, 0.045, 0.002)


WOOD = ((140, 0.05, 0.7), (310, 0.04, 1.0), (560, 0.03, 0.8), (920, 0.02, 0.6), (1500, 0.012, 0.4), (2300, 0.008, 0.25))
STONE = ((800, 0.012, 1.0), (1700, 0.008, 0.8), (2900, 0.006, 0.6), (4300, 0.004, 0.4))
STEEL = ((220, 0.14, 0.5), (517, 0.24, 1.0), (893, 0.2, 0.8), (1340, 0.17, 0.7), (1987, 0.14, 0.55), (2750, 0.1, 0.4), (3610, 0.08, 0.3), (4720, 0.05, 0.2))
ICE = ((1100, 0.03, 1.0), (2300, 0.025, 0.8), (3700, 0.018, 0.6), (5200, 0.012, 0.4), (7400, 0.008, 0.25))


def thud_wood(rng):
    """A block of wood knocked: solid, a tock."""
    return fade(struck(rng, secs(0.22), WOOD, (300, 4000, 0.004, 0.5), 0.5), 0.03)


def thud_stone(rng):
    """Stone knocked: a hard clack, heavy, and a little grit."""
    n = secs(0.22)
    out = struck(rng, n, STONE, (500, 5500, 0.007, 1.0), 0.45)
    for _ in range(10):
        place(out, unit(click(rng, 1500, 6000, 0.001)), 0.01 + rng.exponential(0.04), 0.1 * rng.random())
    return fade(out, 0.03)


def thud_steel(rng):
    """Steel knocked: a clank, ringing on a little."""
    n = secs(0.6)
    return fade(room(rng, struck(rng, n, STEEL, (1200, 9000, 0.002, 0.8), 0.6, 0.01), 0.08, 0.06), 0.1)


def thud_rubber(rng):
    """Rubber bouncing off something: a dull, springy bomp."""
    n = secs(0.25)
    out = tone(n, 230, 115, 0.025) * decay(n, 0.05, 0.003)
    out += 0.5 * modes(n, [(410, 0.035, 1.0), (640, 0.02, 0.5)], 0.003)
    out += 0.45 * unit(lp(white(rng, n), 900)) * decay(n, 0.014, 0.002)
    return fade(out, 0.03)


def thud_ice(rng):
    """Ice knocked: bright and hard, a clink."""
    return fade(struck(rng, secs(0.2), ICE, (2000, 12000, 0.002, 0.8), 0.15), 0.03)


def thud_foam(rng):
    """Foam landing: hardly more than a pat."""
    n = secs(0.16)
    out = unit(lp(hp(white(rng, n), 120), 1000)) * decay(n, 0.022, 0.004)
    out += 0.4 * tone(n, 130, 90, 0.02) * decay(n, 0.03, 0.005)
    return fade(out, 0.03)


def wood_break(rng):
    """A block of wood broken: a heavy crack, the grain splitting, and
    the pieces dropping."""
    n = secs(0.8)
    out = np.zeros(n)
    m = secs(0.3)
    place(out, struck(rng, m, WOOD, (300, 5000, 0.006, 1.0), 1.0), 0.0, 1.0)
    place(out, unit(bp(white(rng, m), 400, 4500)) * decay(m, 0.03) * (0.4 + 0.6 * rough(rng, m, 300)), 0.0, 0.8)
    # The grain letting go: cracks one after another, slowing.
    at = 0.01
    for k in range(18):
        at += rng.exponential(0.006 + 0.003 * k)
        place(out, unit(click(rng, 500, 5000, rng.uniform(0.001, 0.004))), at, rng.uniform(0.3, 0.8) * np.exp(-at / 0.2))
        f = log_uniform(rng, 250, 1200)
        place(out, modes(m, [(f, 0.015, 1.0), (f * 2.3, 0.008, 0.5)]), at, 0.4 * np.exp(-at / 0.2))
    for _ in range(5):
        at = rng.uniform(0.28, 0.62)
        place(out, struck(rng, m, WOOD, (300, 4000, 0.004, 0.5), 0.3, 0.1), at, rng.uniform(0.15, 0.3) * (0.95 - at))
    return fade(room(rng, sat(out, 1.6), 0.06, 0.06), 0.04)


def ice_break(rng):
    """Ice shattering: a crack, a crunch as it goes to pieces, and the
    lumps of it skittering."""
    n = secs(0.9)
    out = np.zeros(n)
    m = secs(0.25)
    place(out, unit(hp(white(rng, m), 900)) * decay(m, 0.005, 0.0002), 0.0, 1.0)
    place(out, unit(bp(white(rng, m), 900, 8000)) * decay(m, 0.045) * (0.3 + 0.7 * rough(rng, m, 350)), 0.0, 0.8)
    place(out, tone(m, 90, 55, 0.03) * decay(m, 0.04, 0.002), 0.0, 0.4)
    for _ in range(40):
        f0 = log_uniform(rng, 900, 4500)
        place(out, shard(rng, f0, rng.uniform(0.008, 0.03), m), rng.exponential(0.045), 0.25 * rng.uniform(0.25, 1.0))
    for _ in range(12):
        at = 0.15 + rng.exponential(0.16)
        loud = 0.22 * rng.uniform(0.3, 1.0) * np.exp(-at / 0.4)
        gap = rng.uniform(0.04, 0.09)
        for _ in range(rng.integers(1, 4)):
            place(out, struck(rng, m, ICE, (2000, 12000, 0.002, 0.8), 0.2, 0.15), at, loud)
            at += gap
            gap *= 0.6
            loud *= 0.5
    return fade(room(rng, out, 0.06, 0.06, 600, 8000), 0.04)


def foam_break(rng):
    """Foam snapped apart: a dry snap, a squeak, and it crumbling."""
    n = secs(0.45)
    out = np.zeros(n)
    m = secs(0.2)
    place(out, unit(bp(white(rng, m), 600, 6000)) * decay(m, 0.012, 0.0005), 0.0, 1.0)
    place(out, tone(m, 180, 110, 0.02) * decay(m, 0.03, 0.002), 0.0, 0.15)
    for at, f in ((0.02, 1700), (0.07, 2300)):
        k = secs(0.05)
        squeak = tone(k, f, f * 1.35, 0.03) * np.hanning(k) * (0.5 + 0.5 * rough(rng, k, 400))
        place(out, squeak, at, 0.12)
    for _ in range(90):
        at = 0.01 + rng.exponential(0.08)
        place(out, unit(click(rng, 1500, 8000, rng.uniform(0.0005, 0.002))), at, 0.3 * rng.random() ** 2 * np.exp(-at / 0.15))
    return fade(out, 0.04)


# Blows and falls.


def land(rng):
    """Landing on both feet, one a moment after the other."""
    n = secs(0.24)
    out = np.zeros(n)
    for at, loud in ((0.0, 1.0), (0.014, 0.7)):
        place(out, tone(n, 88, 48, 0.04) * decay(n, 0.06, 0.003), at, loud)
        place(out, unit(lp(white(rng, n), 1400)) * decay(n, 0.016, 0.001), at, 0.55 * loud)
    out += 0.07 * unit(bp(white(rng, n), 1500, 5000)) * hump(n, 0.015, 0.05)
    return fade(out, 0.03)


def jump(rng):
    """Pushing off the ground: the feet, and clothes."""
    n = secs(0.16)
    out = 0.25 * tone(n, 115, 70, 0.03) * decay(n, 0.03, 0.004)
    out += unit(bp(white(rng, n), 450, 2600)) * hump(n, 0.012, 0.03) * (0.5 + 0.5 * rough(rng, n, 120))
    return fade(out, 0.03)


def punch(rng):
    """A fist landing."""
    n = secs(0.2)
    out = unit(bp(white(rng, n), 250, 2800)) * decay(n, 0.014, 0.0008)
    out += 0.95 * tone(n, 140, 60, 0.03) * decay(n, 0.05, 0.002)
    return fade(sat(out, 1.4), 0.03)


def hammer_hit(rng):
    """The hammer coming down on someone: heavy, with the ring of its
    head."""
    n = secs(0.48)
    out = 0.8 * tone(n, 96, 50, 0.05) * decay(n, 0.1, 0.002)
    out += 0.9 * unit(lp(white(rng, n), 2600)) * decay(n, 0.012)
    out += modes(n, [(162, 0.12, 0.5), (1130, 0.12, 0.2), (2610, 0.07, 0.14), (4170, 0.04, 0.08)])
    return fade(room(rng, sat(out, 1.3), 0.08, 0.06), 0.04)


def stomp(rng):
    """A brute's foot coming down: the ground shaking, and grit jumping."""
    n = secs(0.68)
    out = tone(n, 58, 32, 0.12) * decay(n, 0.2, 0.004)
    out += 0.8 * unit(lp(white(rng, n), 600)) * decay(n, 0.1, 0.002)
    out += 0.5 * unit(lp(white(rng, n), 90)) * decay(n, 0.3, 0.01)
    for _ in range(36):
        at = 0.04 + rng.exponential(0.14)
        place(out, unit(click(rng, 800, 4200, rng.uniform(0.0008, 0.002))), at, 0.12 * rng.random() * np.exp(-at / 0.3))
    return fade(sat(out, 1.3), 0.05)


def door(rng):
    """A car's door shut: its latch, then the weight of it."""
    n = secs(0.3)
    out = np.zeros(n)
    place(out, modes(n, [(2100, 0.008, 1.0), (3400, 0.006, 0.7)]), 0.0, 0.25)
    place(out, unit(click(rng, 1500, 6000, 0.001)), 0.0, 0.3)
    thunk = modes(n, [(82, 0.09, 1.0), (131, 0.07, 0.7), (205, 0.05, 0.4), (330, 0.03, 0.25)], 0.002)
    place(out, unit(thunk) + 0.6 * unit(lp(white(rng, n), 500)) * decay(n, 0.03, 0.002), 0.022, 1.0)
    place(out, unit(bp(white(rng, n), 1200, 2600)) * decay(n, 0.025, 0.002), 0.04, 0.1)
    return fade(out, 0.03)


PANEL = ((287, 0.25, 1.0), (431, 0.22, 0.8), (613, 0.18, 0.7), (947, 0.14, 0.5), (1380, 0.1, 0.4), (1930, 0.08, 0.3), (2710, 0.06, 0.2), (3650, 0.05, 0.12))


def crunch(rng, n, pitch=1.0):
    """Something of sheet steel run into: the blow, its panels crumpling
    and ringing (`pitch` times as high)."""
    out = 0.5 * tone(n, 76 * pitch, 40 * pitch, 0.06) * decay(n, 0.12, 0.002)
    out += unit(bp(white(rng, n), 180 * pitch, 4500 * pitch)) * decay(n, 0.11, 0.001) * (0.35 + 0.65 * rough(rng, n, 400))
    return out + 0.4 * unit(modes(n, [(f * pitch, tau / pitch, amp) for f, tau, amp in PANEL]))


def crash(rng):
    """A car running into something: the blow, its panels crumpling and
    ringing."""
    n = secs(0.6)
    return fade(room(rng, sat(crunch(rng, n), 2.4), 0.1, 0.09), 0.08)


def wreck(rng):
    """A wreck falling apart: its panels giving way one after another,
    and the bits of it coming down, ringing and rattling."""
    n = secs(1.5)
    out = sat(crunch(rng, n, 0.8), 2.4)
    m = secs(0.5)
    for at, loud in ((0.11, 0.6), (0.27, 0.4)):
        place(out, sat(crunch(rng, m, rng.uniform(1.1, 1.5)), 2.0), at, loud)
    # Its parts landing: each a clank, bouncing once or twice.
    for _ in range(9):
        at = rng.uniform(0.3, 1.0)
        f = log_uniform(rng, 350, 1500)
        loud = rng.uniform(0.12, 0.3) * (1.3 - at)
        for _ in range(rng.integers(1, 4)):
            part = modes(m, [(f, 0.06, 1.0), (f * 1.52, 0.05, 0.7), (f * 2.4, 0.035, 0.5), (f * 3.7, 0.02, 0.3)])
            place(out, unit(part), at, loud)
            place(out, unit(click(rng, 800, 6000, 0.002)), at, 0.5 * loud)
            at += rng.uniform(0.06, 0.14)
            loud *= 0.5
    # And the small bits: bolts, glass.
    for _ in range(22):
        at = rng.uniform(0.2, 1.3)
        f = log_uniform(rng, 1800, 6000)
        place(out, modes(m, [(f, 0.02, 1.0), (f * 1.52, 0.014, 0.6), (f * 2.4, 0.01, 0.4)]), at, 0.07 * rng.uniform(0.3, 1.0) * (1.5 - at))
        place(out, unit(click(rng, 2000, 9000, 0.001)), at, 0.04)
    return fade(room(rng, out, 0.12, 0.1), 0.1)


# Bangs.


def bang(rng, n, crack, body, punch, tail, drive):
    """A shot: the `crack` of it (seconds to die away), its `body` (up to
    which Hz, seconds), the `punch` behind it (from Hz, to Hz, seconds, how
    loud) and its `tail` rolling away (seconds, how loud)."""
    out = unit(hp(white(rng, n), 1500)) * decay(n, crack, 0.0001)
    out += 1.2 * unit(hp(lp(white(rng, n), body[0]), 250)) * decay(n, body[1], 0.0004)
    out += 0.5 * punch[3] * tone(n, punch[0], punch[1], punch[2] * 0.5) * decay(n, punch[2], 0.0006)
    out = sat(out, drive)
    place(out, unit(bp(white(rng, n), 350, 4000)) * decay(n, tail[0], 0.004), 0.008, 1.5 * tail[1])
    return out


def gun_fire(rng):
    n = secs(0.45)
    out = bang(rng, n, 0.006, (2200, 0.035), (170, 70, 0.045, 0.9), (0.12, 0.2), 3.0)
    return fade(room(rng, out, 0.12, 0.1), 0.05)


def shotgun_fire(rng):
    """The shotgun, and its pump worked after."""
    n = secs(0.66)
    out = bang(rng, n, 0.008, (2800, 0.07), (112, 45, 0.09, 1.1), (0.2, 0.3), 3.5)
    out = room(rng, out, 0.16, 0.12)
    for at, pitch in ((0.37, 1.0), (0.47, 1.25)):
        slide = unit(click(rng, 1500, 5500, 0.004))
        place(out, slide + 0.6 * modes(len(slide), [(900 * pitch, 0.01, 1.0), (2300 * pitch, 0.006, 0.5)]), at, 0.14)
    return fade(out, 0.04)


def smg_fire(rng):
    n = secs(0.13)
    return fade(bang(rng, n, 0.004, (3000, 0.016), (240, 110, 0.02, 0.8), (0.035, 0.15), 2.5), 0.03)


def explosion(rng):
    """A blast: the crack, the roar dulling as it rolls away over a deep
    boom, and bits coming down."""
    n = secs(1.7)
    t = clock(n)
    out = unit(hp(white(rng, n), 800)) * decay(n, 0.012, 0.0002)
    out += 1.3 * unit(sweep_lp(white(rng, n), 140 + 5200 * np.exp(-t / 0.11)) * np.exp(-t / 0.33))
    out += 1.0 * tone(n, 62, 30, 0.25) * decay(n, 0.45, 0.004)
    out += 0.9 * unit(lp(white(rng, n), 110)) * decay(n, 0.6, 0.02) * (0.55 + 0.45 * rough(rng, n, 9))
    out = sat(out, 2.4)
    for _ in range(44):
        at = 0.07 + rng.exponential(0.3)
        place(out, unit(click(rng, 900, 5200, rng.uniform(0.001, 0.003))), at, 0.1 * rng.random() * np.exp(-at / 0.5))
    return fade(room(rng, out, 0.3, 0.14, 120, 3000), 0.15)


# The skateboard.

DECK = ((165, 0.06, 1.0), (255, 0.07, 0.8), (495, 0.04, 0.5), (880, 0.025, 0.3))


def board_roll(rng):
    """Its wheels rolling over concrete, going round: the rumble of them
    through the deck, and their bearings."""
    n = secs(2.0)

    def shape(f):
        deck = peak_at(f, 240, 50, 1.6) * peak_at(f, 510, 90, 1.2) * peak_at(f, 880, 140, 0.8)
        bearings = peak_at(f, 2900, 160, 0.6)
        return band(f, 120, 700, 1.0) * deck * bearings * band(f, 30, 3200, 2.0)

    grain = loop_noise(rng, n, lambda f: band(f, 2, 45, 1.5))
    out = loop_noise(rng, n, shape) * (1.0 + 0.3 * grain)
    return out


def board_scrape(rng):
    """Its wheels sliding sideways over concrete (or a shoe dragged along
    it), going round: a harsh, chattering scrape."""
    n = secs(1.0)
    t = clock(n)
    grit = np.abs(loop_noise(rng, n, lambda f: band(f, 20, 220, 1.5)))
    out = loop_noise(rng, n, lambda f: band(f, 1100, 5200, 1.5) * peak_at(f, 2400, 500, 1.0)) * (0.45 + 0.55 * unit(grit))
    out += 0.35 * loop_noise(rng, n, lambda f: band(f, 180, 650, 1.5))
    return out * (1.0 + 0.25 * np.sin(2 * np.pi * 68 * t))


def board_pop(rng):
    """Its tail snapped down on the ground to pop it up, and the front
    foot's flick along the grip tape."""
    n = secs(0.3)
    out = 0.8 * unit(hp(white(rng, n), 1500)) * decay(n, 0.0015, 0.0001)
    tail = [(410, 0.03, 1.0), (770, 0.025, 0.8), (1230, 0.018, 0.6), (2050, 0.012, 0.45), (3300, 0.008, 0.3), (4700, 0.005, 0.2)]
    out += unit(modes(n, tail, 0.0003))
    out += 0.6 * tone(n, 210, 150, 0.01) * decay(n, 0.03, 0.0005)
    out += 0.7 * unit(bp(white(rng, n), 900, 5500)) * decay(n, 0.01, 0.0003)
    t = clock(n)
    flick = np.exp(-0.5 * ((t - 0.085) / 0.03) ** 2) * (0.4 + 0.6 * rough(rng, n, 500))
    out += 0.16 * unit(bp(white(rng, n), 2500, 8000)) * flick
    return fade(out, 0.03)


def board_land(rng):
    """It landing on its wheels: front trucks, then back, the deck knocking,
    and rolling off."""
    n = secs(0.36)
    out = np.zeros(n)
    for at, loud in ((0.0, 1.0), (0.03, 0.85)):
        place(out, unit(bp(white(rng, n), 250, 1700)) * decay(n, 0.02, 0.0005), at, 0.9 * loud)
        place(out, unit(modes(n, [(f * rng.uniform(0.96, 1.04), tau, amp) for f, tau, amp in DECK])), at, loud)
        place(out, modes(n, [(2450, 0.012, 1.0), (3700, 0.008, 0.75)]), at, 0.16 * loud)
        place(out, unit(bp(white(rng, n), 2000, 6000)) * decay(n, 0.006, 0.0003), at, 0.25 * loud)
    out += 0.14 * unit(bp(white(rng, n), 150, 900)) * hump(n, 0.03, 0.09)
    return fade(out, 0.04)


def board_push(rng):
    """A foot pushing it along: set down, and scuffing back over the
    concrete."""
    n = secs(0.4)
    out = 0.4 * tone(n, 100, 65, 0.03) * decay(n, 0.03, 0.004)
    out += 0.3 * unit(lp(white(rng, n), 1200)) * decay(n, 0.012, 0.002)
    scuff = unit(bp(white(rng, n), 700, 4200)) * hump(n, 0.05, 0.08) * (0.4 + 0.6 * rough(rng, n, 300))
    place(out, scuff, 0.02, 1.0)
    return fade(out, 0.05)


# Engines, each going round at a steady speed (the game plays it faster and
# slower as it revs).


def steady(x, n, work):
    """`work` done to `x` (`n` samples that go round) as it would be had it
    gone round for ever: what comes out goes round too."""
    return work(np.tile(x, 3))[-n:]


def engine(rng, cycle, fires, pipes, top, rasp, uneven=0.07, edge=1.5, length=2.0):
    """An engine at `cycle` turns of its whole cycle a second (every
    cylinder firing once in each): `fires` are when in the cycle each
    does (a share of it) and how hard; `pipes` what its exhaust rings at
    (Hz, how sharply, how loud); nothing above `top` Hz; `rasp` how much of
    the roughness of each firing is heard (how loud, from Hz, to Hz);
    `edge` how much its higher parts are brought out."""
    n = secs(length)
    turns = int(round(cycle * length))
    pulses = np.zeros(n)
    for turn in range(turns):
        lump = 1.0 + uneven * rng.standard_normal()
        for when, hard in fires:
            at = ((turn + when + 0.004 * rng.standard_normal()) / turns * n) % n
            i, part = int(at), at - int(at)
            loud = hard * lump * (1.0 + uneven * rng.standard_normal())
            pulses[i] += loud * (1.0 - part)
            pulses[(i + 1) % n] += loud * part

    def exhaust(x):
        # (Each firing a push of gas, then the pipe ringing with it.)
        push = lp(x, 2.0 * cycle * len(fires), 2)
        out = 0.5 * push
        for f, q, loud in pipes:
            b, a = iirpeak(f, q, fs=SR)
            out = out + loud * lfilter(b, a, push)
        out = hp(out, 28)
        return lp(out + edge * hp(out, 300), top)

    out = sat(steady(pulses, n, exhaust), 1.8)
    # The roughness of it: noise let out with each firing.
    gate = unit(steady(pulses, n, lambda x: lp(np.abs(x), 90, 1)))
    hiss = steady(white(rng, n), n, lambda x: bp(x, rasp[1], rasp[2]))
    out += rasp[0] * unit(hiss * (0.25 + 0.75 * gate))
    return out


def engine_sedan(rng):
    """A car's: four cylinders, evenly, smooth."""
    fires = ((0.0, 1.0), (0.25, 0.92), (0.5, 1.05), (0.75, 0.9))
    return engine(rng, 20, fires, ((95, 5, 1.6), (210, 6, 1.6), (480, 5, 1.2), (1100, 4, 0.7)), 2200, (0.1, 400, 2500), 0.05, 2.0)


def engine_jeep(rng):
    """The jeep's: eight, each bank's pipe getting them unevenly, a
    burble."""
    hard = (1.0, 0.5, 1.0, 1.0, 0.5, 1.0, 0.5, 0.5)
    fires = tuple((k / 8, h) for k, h in enumerate(hard))
    return engine(rng, 13, fires, ((70, 5, 1.8), (150, 6, 1.8), (330, 5, 1.3), (800, 4, 0.8)), 1800, (0.16, 250, 2000), 0.09, 2.0)


def engine_motorcycle(rng):
    """The motorcycle's: two, one soon after the other, then a gap; raspy."""
    fires = ((0.0, 1.0), (0.375, 0.88))
    return engine(rng, 38, fires, ((160, 5, 1.5), (420, 6, 1.8), (950, 6, 1.5), (2100, 5, 1.0)), 4500, (0.2, 700, 5000), 0.08, 6.0)


def engine_arthropod(rng):
    """The arthropod's motors: a whine over a hum, with their gears."""
    n = secs(2.0)
    t = clock(n)
    # (Wavering a little, each waver a whole number of times round.)
    waver = 1.0 + 0.004 * np.sin(2 * np.pi * 3 * t / 2.0) + 0.003 * np.sin(2 * np.pi * 7 * t / 2.0 + 1.0)
    turn = 2 * np.pi * np.cumsum(waver) / SR
    turn *= round(turn[-1] / (2 * np.pi) * 420 * 2) / (turn[-1] / (2 * np.pi) * 420 * 2)
    out = np.zeros(n)
    for k, loud in ((1, 1.0), (2, 0.55), (3, 0.3), (6, 0.22), (12, 0.08)):
        out += loud * np.sin(420 * k * turn + rng.uniform(0, 6.28))
    out *= 0.8 + 0.2 * loop_noise(rng, n, lambda f: band(f, 3, 30, 1.5))
    out += 0.5 * np.sin(2 * np.pi * 105 * t) + 0.25 * np.sin(2 * np.pi * 210 * t)
    gears = loop_noise(rng, n, lambda f: peak_at(f, 1330, 40, 30.0) * peak_at(f, 2660, 70, 12.0) * band(f, 600, 5000, 2.0))
    out = unit(out) + 0.35 * gears
    return out


def rotor(rng):
    """The helicopter: its blades beating the air, the engine's whine over
    them, and its tail rotor's buzz."""
    n = secs(2.0)
    t = clock(n)
    beats = 24
    hits = np.zeros(n)
    for k in range(beats):
        at = int(((k + 0.03 * rng.standard_normal()) / beats * n) % n)
        hits[at] += 1.0 + 0.08 * rng.standard_normal()
    # Each blade's beat: the thump of it, and the air torn after.
    k = secs(0.07)
    shape = np.exp(-0.5 * ((clock(k) - 0.02) / 0.009) ** 2)
    swell = unit(steady(hits, n, lambda x: fftconvolve(x, shape)[: len(x)]))
    thump = unit(steady(hits, n, lambda x: hp(lp(x, 85, 2), 30)))
    air = steady(white(rng, n), n, lambda x: bp(x, 250, 2600))
    out = 1.0 * thump + 0.55 * unit(air * (0.12 + 0.88 * swell))
    out += 0.07 * (np.sin(2 * np.pi * 3100 * t) + 0.6 * np.sin(2 * np.pi * 4650 * t)) * (0.85 + 0.15 * loop_noise(rng, n, lambda f: band(f, 2, 20, 1.5)))
    out += 0.12 * loop_noise(rng, n, lambda f: band(f, 1800, 7000, 1.5))
    buzz = sum(np.sin(2 * np.pi * 96 * j * t) / j for j in range(1, 9))
    return out + 0.05 * unit(buzz)


# Each sound: what makes it, and how loud its loudest moment is (of full).
SOUNDS = {
    "splash": (splash, 0.9),
    "glob_splat": (glob_splat, 0.7),
    "glass_break": (glass_break, 0.9),
    "crate_thud": (crate_thud, 0.85),
    "crate_break": (crate_break, 0.9),
    "land": (land, 0.6),
    "jump": (jump, 0.3),
    "punch": (punch, 0.6),
    "hammer_hit": (hammer_hit, 0.9),
    "stomp": (stomp, 0.65),
    "door": (door, 0.55),
    "crash": (crash, 0.8),
    "wreck": (wreck, 0.85),
    "thud_wood": (thud_wood, 0.85),
    "thud_stone": (thud_stone, 0.85),
    "thud_steel": (thud_steel, 0.8),
    "thud_rubber": (thud_rubber, 0.75),
    "thud_ice": (thud_ice, 0.7),
    "thud_foam": (thud_foam, 0.35),
    "wood_break": (wood_break, 0.9),
    "ice_break": (ice_break, 0.9),
    "foam_break": (foam_break, 0.6),
    "engine_sedan": (engine_sedan, 0.45),
    "engine_jeep": (engine_jeep, 0.6),
    "engine_motorcycle": (engine_motorcycle, 0.55),
    "engine_arthropod": (engine_arthropod, 0.4),
    "rotor": (rotor, 0.8),
    "gun_fire": (gun_fire, 0.9),
    "shotgun_fire": (shotgun_fire, 0.8),
    "smg_fire": (smg_fire, 0.7),
    "explosion": (explosion, 0.9),
    "board_roll": (board_roll, 0.5),
    "board_scrape": (board_scrape, 0.6),
    "board_pop": (board_pop, 0.85),
    "board_land": (board_land, 0.8),
    "board_push": (board_push, 0.5),
    "stalker_target": (stalker_target, 0.7),
    "stalker_hurt": (stalker_hurt, 0.5),
}


def make(name):
    """The sound called `name`, as samples."""
    recipe, peak = SOUNDS[name]
    return (peak * unit(recipe(np.random.default_rng(zlib.crc32(name.encode()))))).astype(np.float32)


def write(path, x):
    command = ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", "1", "-i", "-"]
    command += ["-c:a", "libvorbis", "-q:a", "6", "-fflags", "+bitexact", "-flags:a", "+bitexact", path]
    subprocess.run(command, input=x.tobytes(), check=True)


def main(args):
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "sfx")
    if args[:1] == ["-o"]:
        out, args = args[1], args[2:]
    if any(a.startswith("-") for a in args) or any(a not in SOUNDS for a in args):
        sys.exit(__doc__ + "\n\nThe sounds: " + " ".join(SOUNDS))
    os.makedirs(out, exist_ok=True)
    for name in args or SOUNDS:
        x = make(name)
        write(os.path.join(out, name + ".ogg"), x)
        print(f"{name}: {len(x) / SR:.2f} s, rms {np.sqrt((x ** 2).mean()):.3f}")


if __name__ == "__main__":
    main(sys.argv[1:])
