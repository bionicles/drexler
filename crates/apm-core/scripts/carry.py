#!/usr/bin/env python3
"""Can the arms of the largest chamber put a car together in thirty seconds, and what do their hands have to bear?

    uv run --python 3.11 --with "numpy<2.3" carry.py [PRESSURE] [SPEED] [RAMP]

The 27 moves are those of the film (`schedule.rs` in apm-core, `arm.rs` in apm-scene): from a shelf up, out, to above the car, and down.
Each of their five legs is a straight line that begins and ends at rest, as short in time as three limits allow: the mean PRESSURE on the
hand's pads (Pa), the greatest SPEED (m/s), and a RAMP (s) in which every push grows from nothing. The arm is as elastic as its two links,
which are hollow frames of diamond: it bends at shoulder, elbow and wrist, differently in every pose. Its shoulder goes ahead by as much
as the hand would lag behind for the load that it expects. The script then lets loads, stiffness and mounts be a little off, follows the
hand step by step, and prints how far it still swings when it should stand still, and the pull at the edge of its pads.

The part weighs 50 kg, more than any other. Damping, the arm's own upper modes and motors are left out. The model is by a reviewer, an AI
(OpenAI Codex), and was checked against our own sums for an arm that swings in one direction (`web/src/benches/steering.ts`).
"""

import re
import sys
from pathlib import Path

import numpy as np

PRESSURE, SPEED, RAMP = (float(v) for v in [*sys.argv[1:4], *("150e3", "9", "0.018")[len(sys.argv) - 1 :]])
CORE = Path(__file__).resolve().parents[1] / "src"
SIZE = 6.4  # of the chamber, m; all other lengths count in it
SLOT = 30 * (0.845 - 0.108) / 26  # from one part to the next when a car takes 30 s, s
LOAD, GRAVITY = 50.0, np.array([0, 9.81, 0])
ROUND = 0.18  # share of each push in which it grows
PADS = 0.018 * 0.028 * 2 * SIZE**2  # what the two pads of a hand cover, m²
norm = lambda v: np.linalg.norm(v, axis=-1)
smooth = lambda s: np.clip(s, 0, 1) ** 3 * (10 + np.clip(s, 0, 1) * (6 * np.clip(s, 0, 1) - 15))

# Which arm carries what from which hatch, in the order of the film. Arms 2 and 3 hang from the ceiling.
arm, hatch = np.array(re.findall(r"\((\d), (\d)\)", (CORE / "schedule.rs").read_text().split("27] = [")[1].split("];")[0]), int).T
ceiling, side, part = arm >= 2, arm % 2 * 2.0 - 1, np.arange(27)
either = lambda hanging, standing: np.where(ceiling, hanging, standing)
shelf = (hatch // 3 - 1) / 6 - 0.205 / 3
room = np.where(hatch // 3 == 2, 0.234 - shelf, 1 / 6 - 0.004)
start = np.array([-0.392 + 0 * part, shelf + 0.05, (hatch % 3 - 1) * 3.9 / SIZE / 3]).T
goal = np.array([0.155 + 0.2 * (1 - part // 3 % 3), -0.155 + 0.1 * (part // 9), np.choose(part % 3, [0.0, -0.09, 0.09])]).T
raised, above = start.copy(), goal.copy()
raised[:, 1] += either(0.239, 0.109) * np.maximum(0, room - 0.134)
above[:, 1] += either(0.007, 0.004)
out = np.array([either(-0.141, -0.307), raised[:, 1], side * np.where(hatch % 3 == 1, either(-0.037, 0.102), either(0.077, 0.113))]).T
near = out.copy()
near[:, 0] += 0.02
near[:, 1] += either(0.121, 0.983) * (above[:, 1] - near[:, 1])
legs = np.diff(np.stack([start, raised, out, near, above, goal], axis=1), axis=1) * SIZE
long = norm(legs)

# The shortest time for every leg.
limit = PRESSURE * PADS / (1.1 * LOAD)
push = np.minimum((limit - 9.81) * long / abs(legs[..., 1]).clip(1e-10), limit * long / np.hypot(legs[..., 0], legs[..., 2]).clip(1e-10))
fast = np.minimum(SPEED, np.sqrt(long * push * (1 - ROUND)))
speeding = fast / (push * (1 - ROUND))
ramp = ROUND * speeding
shortest = np.maximum(2 * RAMP, np.minimum(0.5 * (RAMP + np.sqrt(RAMP**2 + 4 * long / push)), RAMP + SPEED / push))
speeding = np.where(ramp < RAMP, shortest, speeding)
ramp = np.maximum(RAMP, ramp)
fast = np.minimum.reduce([long / speeding, push * (speeding - ramp), np.full_like(long, SPEED)])
push = fast / (speeding - ramp)
takes = speeding + long / fast
lasts, begins = takes.sum(1), np.cumsum(takes, axis=1) - takes


def way(t):
    """Where the hand is meant to be at `t`, and how it speeds up."""
    passed = np.clip(t[..., None] - begins, 0, takes)
    early = passed < takes / 2
    u = np.where(early, passed, takes - passed)
    faster = far = 0
    for at, sign in ((0, 1), (speeding - ramp, -1)):
        s, rest = np.clip((u - at) / ramp, 0, 1), np.maximum(0, u - at - ramp)
        faster += sign * s * s * (3 - 2 * s)
        far += sign * (ramp**2 * s**4 * (0.25 - 0.1 * s) + rest * (0.5 * ramp + 0.5 * rest))
    along = lambda f: ((f / long)[..., None, :] @ legs).squeeze(-2)
    return start * SIZE + along(np.where(early, push * far, long - push * far)), along(np.where(early, push * faster, -push * faster))


# How the arm bends: two links and a stem, hollow frames of which a ninth of 5 % carries.
MODULUS = 1050e9 * 0.05 / 9
LINKS, THICK = np.array([0.239, 0.182, 0.020]) * SIZE, np.array([0.01675, 0.012, 0.006]) * SIZE
JOINTS = 3 * MODULUS * np.pi * THICK**4 / 4 / LINKS
OWN = 0.24 * (np.pi * THICK**2 * LINKS * 3515 * 0.05).sum()  # what of its own weight swings along, kg


def soft_min(a, b, k):
    return np.minimum(a, b) - 0.25 * k * np.maximum(0, 1 - abs(a - b) / k) ** 2


def clip(x, low, high, k):
    return soft_min(-soft_min(-x, -low, k), high, k)


def swings(place):
    """How fast the arm swings along its three axes when the hand is at `place`, 1/s, and these axes."""
    wrist = place / SIZE + [0, 0.070, 0]
    x, y, z = np.moveaxis(wrist, -1, 0)
    at, on = clip(x, -0.392, 0.372, 0.05), [-0.392, -0.062, 0.372]
    rail = sum(f * (at - on[j - 2]) * (at - on[j - 1]) / (on[j] - on[j - 2]) / (on[j] - on[j - 1]) for j, f in enumerate([either(-0.075, -0.151), either(0.181, 0.031), 0.430]))
    high, wide = either(0.172, -0.172), side * either(0.066, 0.235)
    reach = np.sqrt(np.maximum(1e-4, (0.985 * 0.421) ** 2 - (high - y) ** 2 - (wide - z) ** 2))
    shoulder = np.stack(np.broadcast_arrays(x + clip(rail - x, -reach, reach, 0.01), high, wide), axis=-1)
    along = wrist - shoulder
    apart = norm(along)
    along /= apart[..., None]
    share = (0.239**2 + apart**2 - 0.182**2) / (0.478 * apart)
    top = [0.0, 1.0, 0.0] - along * along[..., 1:2]
    top /= norm(top)[..., None]
    lean = either(1.550, -0.109) + either(-0.182, -0.481) * smooth((x + 0.30) / 0.45) + either(0.29, 3.375) * (wide - z) * side
    across = top * np.cos(lean)[..., None] + np.cross(top, along) * (side * np.sin(lean))[..., None]
    elbow = shoulder + 0.239 * (along * share[..., None] + across * np.sqrt(1 - share**2)[..., None])
    gives = np.eye(3) * np.sum(LINKS / (MODULUS * np.pi * THICK**2))
    for joint, stiff in zip((shoulder, elbow, wrist), JOINTS):
        arm_ = place - SIZE * joint
        gives = gives + ((arm_**2).sum(-1)[..., None, None] * np.eye(3) - arm_[..., None] * arm_[..., None, :]) / stiff
    values, axes = np.linalg.eigh(gives)
    return 1 / np.sqrt((LOAD + OWN) * values[..., ::-1]), axes[..., ::-1]


def follow(steps=4096):
    """For each case of errors (load, stiffness, mount) and move: how far the hand still swings at the end, m, and the hardest pull at an edge, Pa."""
    cases = np.array([(a, b, c) for a in (0, -0.001, 0.001, -0.01, 0.01, -0.05, 0.05) for b in (0, -0.001, 0.001, -0.01, 0.01) for c in (0, -0.001, 0.001, -0.01, 0.01)])
    load, stiff, mount = cases.T[:, :, None, None]
    weigh = LOAD * (1 + load)
    ratio = (1 + stiff) * (LOAD + OWN) / (weigh + OWN)
    step, turn = lasts / steps, SLOT * (lasts / (LASTS * SLOT)).max()
    x = np.zeros((len(cases), 27, 3))
    v, edge = x.copy(), np.zeros((len(cases), 27))
    to, back = (lambda axes, a: np.einsum("nij,bni->bnj", axes, a)), (lambda axes, a: np.einsum("nij,bnj->bni", axes, a))
    for k in range(0, steps, 128):
        t = (np.arange(k, k + 128) + 0.5)[:, None] * step
        place, faster = way(t)
        quick, axes = swings(place)
        # The next arm on the same frame begins one turn later, and shakes the mount.
        other = np.roll(way(np.roll(t - lasts + np.roll(lasts, -1) - turn, 1, axis=1))[1], -1, axis=1)
        other[:, -1] = 0
        for w, u, a, shakes in zip(quick, axes, faster, other):
            real = w * np.sqrt(ratio)
            cos, sin = np.cos(real * step[:, None]), np.sin(real * step[:, None])
            f, g = to(u, x), to(u, v)
            rest = to(u, (ratio - 1) * (a + GRAVITY) - mount * shakes) / real**2
            new = cos * f + (1 - cos) * rest + sin * g / real
            x, v = back(u, new), back(u, cos * g - sin * real * (f - rest))
            pull = weigh * (ratio * (a + GRAVITY) - back(u, new * real**2)) / PADS
            tilts = abs(pull[..., 0]) * 0.32 * 0.03 / SIZE / (0.021**2 + 0.018**2 / 12) + abs(pull[..., 2]) * 0.32 * 6 / (0.028 * SIZE)
            edge = np.maximum(edge, pull[..., 1] + tilts)
    quick, axes = swings(goal * SIZE)
    real = quick * np.sqrt(ratio)
    hangs = to(axes, (ratio - 1) * np.broadcast_to(GRAVITY, (1, 27, 3))) / real**2
    return cases, norm(np.hypot(to(axes, x) - hangs, to(axes, v) / real)) + norm(hangs), edge


# How long the moves of the film last, in slots, for how the turns of four arms overlap.
LASTS = either(1.408, 1.365)
if __name__ == "__main__":
    print(f"A car takes {30 * (lasts / (LASTS * SLOT)).max():.1f} s: {PRESSURE / 1e3:.0f} kPa on the pads, {SPEED:g} m/s, pushes that grow in {1e3 * RAMP:.0f} ms")
    cases, left, edge = follow()
    far = norm(goal - start) * SIZE
    for most in (0.001, 0.01, 0.05):
        for others in (0.001, 0.01):
            use = (abs(cases[:, 0]) <= most) & (abs(cases[:, 1:]) <= others).all(1)
            print(f"load off by {100 * most:g} %, stiffness and mount by {100 * others:g} %: still swings by {1e3 * left[use].max():.2f} mm, {100 * (left[use] / far).max():.3f} % of its way; {edge[use].max() / 1e6:.2f} MPa at the edge of the pads")
