#!/usr/bin/env python3
"""The lowest pass between two valleys: which way atoms go from one state to another, and how high that way climbs.

    python learned.py serve &
    uv run --python 3.11 --with "numpy<2.3" passes.py OUT.xyz GUESS.xyz[:frame,frame,...] key=value...

GUESS holds pictures of a way, at least its two ends. The way is drawn anew with `images` pictures at equal distances, its ends are
relaxed, and then all pictures sink together, sideways only, as if a rubber band were laid over the pass (nudged elastic band, with the
tangents of Henkelman and Jónsson 2000). Then the same is done again for the piece around the highest picture alone, ever finer, until
the pictures there are so close that the top cannot lie much above them. Keys:

    held=n,n,...        atoms that are held by the machine: they keep the positions of the guess, which may change along the way
    images=11           pictures, with both ends
    bonds=0             open bonds of the whole; with several numbers, each picture gets the best one
    steps=400           at most
    small=0.05          finished when no picture is pushed sideways by more than this, eV/Å
    ends=1              relax the two ends first
    wait=n,n,...        while the ends are relaxed, these atoms wait until all others have settled, and then all go in short steps, so that
                        nothing leaps over a low pass before it has been looked at
    zooms=2             how often to look closer at the top

Prints the heights in eV above the start. The last word belongs to an accurate method, at the start, the top and the end.
"""

import json
import sys
from pathlib import Path

import numpy as np

from learned import Learned, fall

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


symbols, way = pictures(guess)
way = spread(way, int(key.get("images", 11)))
free = np.ones(len(symbols), bool)
free[[int(n) for n in key.get("held", "").split(",") if n]] = False
field = Learned(symbols, [int(n) for n in key.get("bonds", "0").split(",")])
small, steps = float(key.get("small", 0.05)), int(key.get("steps", 400))


def slide(moving):
    def push(x, worst):
        energy, slope = field.energies(x)
        return np.where(moving[None, :, None], -slope, 0.0), dict(ev=[round(float(e - energy[0]), 3) for e in energy])

    return push


def band(x, _):
    """What pushes the pictures: the slope sideways, and a spring along the way."""
    energy, slope = field.energies(x)
    force = np.where(free[None, :, None], -slope, 0.0)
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
        push[i] = force[i] - (force[i] * tangent).sum() * tangent + 2.0 * (np.linalg.norm(ahead) - np.linalg.norm(behind)) * tangent
    return push, dict(ev=[round(float(e - bottom), 3) for e in energy])


def save(way, energy):
    with open(out, "w") as file:
        for x, e in zip(way, energy):
            file.write(f"{len(symbols)}\n{e - bottom:.3f} eV\n" + "".join(f"{s:2} {p[0]:9.4f} {p[1]:9.4f} {p[2]:9.4f}\n" for s, p in zip(symbols, x)))


if key.get("ends", "1") == "1":
    ends, stride = way[[0, -1]], 0.05
    if "wait" in key:
        others = free.copy()
        others[[int(n) for n in key["wait"].split(",")]] = False
        ends, stride = fall(ends, slide(others), 200, 0.03)[0], 0.01
    ends, n, worst = fall(ends, slide(free), 400, 0.03, stride=stride)
    print(json.dumps(dict(ends="relaxed", steps=n, push=round(worst, 3))), flush=True)
    way = spread(np.concatenate([ends[:1], way, ends[1:]]), len(way))
    np.savez(Path(out).with_suffix(".ends.npz"), ends=ends, symbols=symbols)
bottom = field.energies(way[:1])[0][0]
whole, heights = way, None
for zoom in range(int(key.get("zooms", 2)) + 1):
    way, n, worst = fall(way, band, steps, small, together=True, stride=0.02)
    energy, _ = field.energies(way)
    if zoom == 0:
        whole, heights = way, energy
    else:  # the finer pictures take the place of the piece that they came from
        whole = np.concatenate([whole[:cut], way, whole[cut + 3 :]])
        heights = np.r_[heights[:cut], energy, heights[cut + 3 :]]
    save(whole, heights)
    top = int(np.argmax(heights))
    print(json.dumps(dict(at=f"zoom {zoom}", steps=n, push=round(worst, 3), settled=bool(worst < small), hill=round(float(heights[top] - bottom), 3), ev=[round(float(e - bottom), 3) for e in heights])), flush=True)
    if top in (0, len(whole) - 1):
        break  # downhill all the way
    cut = top - 1
    way = spread(whole[cut : cut + 3], len(way))
print(json.dumps(dict(at="end", hill=round(float(heights.max() - bottom), 3), gain=round(float(heights[-1] - bottom), 3))), flush=True)
