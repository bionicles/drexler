#!/usr/bin/env python3
"""The lowest pass between two valleys: which way atoms go from one state to another, and how high that way climbs.

    python learned.py serve &
    uv run --python 3.11 --with "numpy<2.3" passes.py OUT.xyz GUESS.xyz[:frame,frame,...] key=value...

GUESS holds pictures of a way, at least its two ends. The way is drawn anew with `images` pictures at equal distances, its ends are
relaxed, and then all pictures sink together, sideways only, as if a rubber band were laid over the pass (climbing-image nudged elastic
band, Henkelman and Jónsson 2000). Keys:

    held=n,n,...        atoms that are held by the machine: they keep the positions of the guess, which may change along the way
    images=11           pictures, with both ends
    bonds=0             open bonds of the whole
    steps=400           at most
    small=0.05          finished when no picture is pushed sideways by more than this, eV/Å
    ends=1              relax the two ends first

Prints the heights in eV above the start. The last word belongs to an accurate method, at the start, the top and the end.
"""

import json
import sys
from pathlib import Path

import numpy as np

from learned import Learned

out, guess = sys.argv[1:3]
key = dict(a.split("=") for a in sys.argv[3:])


def pictures(path):
    path, _, wanted = path.partition(":")
    lines = Path(path).read_text().splitlines()
    size = int(lines[0]) + 2
    frames = [int(n) for n in wanted.split(",")] if wanted else range(len(lines) // size)
    rows = [[line.split() for line in lines[size * n + 2 : size * (n + 1)]] for n in frames]
    return [r[0] for r in rows[0]], np.array([[[float(v) for v in r[1:4]] for r in row] for row in rows])


def spread(way, count):
    """The same way in `count` pictures, at equal distances."""
    apart = np.linalg.norm(np.diff(way, axis=0), axis=(1, 2))
    way = way[np.r_[True, apart > 1e-6]]
    length = np.r_[0, np.cumsum(apart[apart > 1e-6])]
    at = np.linspace(0, length[-1], count)
    after = np.clip(np.searchsorted(length, at), 1, len(way) - 1)
    share = ((at - length[after - 1]) / (length[after] - length[after - 1]))[:, None, None]
    return way[after - 1] * (1 - share) + way[after] * share


def fall(x, push, steps, small, together=False):
    """Goes along the push until it is small: fast inertial relaxation (FIRE), each picture for itself or all in step, as the pictures
    of a band have to: otherwise it tangles."""
    speed, step, mix, good = np.zeros_like(x), np.full(len(x), 0.05), np.full(len(x), 0.1), np.zeros(len(x), int)
    worst = np.full(len(x), np.inf)
    for n in range(steps):
        force, note = push(x, worst.max())
        worst = np.linalg.norm(force, axis=2).max(axis=1)
        if worst.max() < small:
            break
        all_of = (lambda v: np.full(len(x), v.sum())) if together else (lambda v: v)
        along = all_of((force * speed).sum(axis=(1, 2))) > 0
        size = lambda v: np.sqrt(all_of((v**2).sum(axis=(1, 2))))[:, None, None] + 1e-12
        speed = np.where(along[:, None, None], (1 - mix[:, None, None]) * speed + mix[:, None, None] * force / size(force) * size(speed), 0)
        good = np.where(along, good + 1, 0)
        step = np.where(along & (good > 5), np.minimum(step * 1.1, 0.12 if together else 0.25), np.where(along, step, step * 0.5))
        mix = np.where(along & (good > 5), mix * 0.99, np.where(along, mix, 0.1))
        speed = speed + force * step[:, None, None]
        move = speed * step[:, None, None]
        far = np.linalg.norm(move, axis=2).max(axis=1)
        x = x + move * np.minimum(1, 0.05 / ((far.max() if together else far) + 1e-12) * np.ones(len(x)))[:, None, None]
        if n % 20 == 0:
            print(json.dumps(dict(step=n, push=round(float(worst.max()), 3), **note)), flush=True)
    return x, n, float(worst.max())


symbols, way = pictures(guess)
way = spread(way, int(key.get("images", 11)))
free = np.ones(len(symbols), bool)
free[[int(n) for n in key.get("held", "").split(",") if n]] = False
field = Learned(symbols, int(key.get("bonds", 0)))
small, steps = float(key.get("small", 0.05)), int(key.get("steps", 400))


def slide(x, worst):
    energy, slope = field.energies(x)
    return np.where(free[None, :, None], -slope, 0.0), dict(ev=[round(float(e - energy[0]), 3) for e in energy])


def band(x, worst):
    """What pushes the pictures: the slope sideways, a spring along the way; and once it lies calmly, the highest one climbs."""
    global climbing
    climbing = bool(climbing or worst < 0.25)
    energy, slope = field.energies(x)
    force = np.where(free[None, :, None], -slope, 0.0)
    top = 1 + int(np.argmax(energy[1:-1]))
    push = np.zeros_like(x)
    for i in range(1, len(x) - 1):
        ahead, behind = x[i + 1] - x[i], x[i] - x[i - 1]
        up, down = energy[i + 1] - energy[i], energy[i - 1] - energy[i]
        if up > 0 > down:
            tangent = ahead
        elif down > 0 > up:
            tangent = behind
        else:
            more, less = max(abs(up), abs(down)), min(abs(up), abs(down))
            tangent = ahead * more + behind * less if energy[i + 1] > energy[i - 1] else ahead * less + behind * more
        tangent = np.where(free[:, None], tangent, 0.0)
        tangent = tangent / (np.linalg.norm(tangent) + 1e-12)
        along = (force[i] * tangent).sum()
        if i == top and climbing:
            push[i] = force[i] - 2 * along * tangent
        else:
            push[i] = force[i] - along * tangent + 2.0 * (np.linalg.norm(ahead) - np.linalg.norm(behind)) * tangent
    return push, dict(ev=[round(float(e - energy[0]), 3) for e in energy], top=top, climbing=climbing)


if key.get("ends", "1") == "1":
    ends, n, worst = fall(way[[0, -1]], slide, 300, 0.03)
    print(json.dumps(dict(ends="relaxed", steps=n, push=round(worst, 3))), flush=True)
    way = spread(np.concatenate([ends[:1], way, ends[1:]]), len(way))
climbing = False
way, n, worst = fall(way, band, steps, small, together=True)
energy, _ = field.energies(way)
height = energy - energy[0]
with open(out, "w") as file:
    for x, h in zip(way, height):
        file.write(f"{len(symbols)}\n{h:.3f} eV\n" + "".join(f"{s:2} {p[0]:9.4f} {p[1]:9.4f} {p[2]:9.4f}\n" for s, p in zip(symbols, x)))
print(json.dumps(dict(at="end", steps=n, push=round(worst, 3), settled=bool(worst < small), hill=round(float(height.max()), 3), gain=round(float(height[-1]), 3), ev=[round(float(h), 3) for h in height])), flush=True)
