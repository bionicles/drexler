#!/usr/bin/env python3
"""Takers strip the hydrogens off a tool, with heat, and moving all the time. Fast quantum mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" strip_hot.py TOOL.txt CH2|C2 OUT.xyz [seed=1 speed=100 lag=0 celsius=27 below=0]

`both_at_once.py` lets everything come to rest at every step. Here, the atoms shake, so one hydrogen goes earlier than the other,
and what is left of the pair has time to do something else before the second one goes. The takers come along the bonds of the
hydrogens at `speed` metres a second, one `lag` \u00c5 behind the other, and stop once both have come close. Hydrogen is as light as it
is. A bath keeps only those atoms warm that are close to the held ones, so that nothing rubs near the pair.

With below=1, the first hydrogen has gone already, and what is left of the pair stands upright. A single taker comes from straight
below, as in `one_by_one.py`.

Prints what is bonded to what every 25 millionths of a billionth of a second, and at the end, cooled down, whether the tool is ready.
"""

import sys

import numpy as np

from both_at_once import SLIM, unit
from fast_quantum import Atoms, say, tool_end
from one_by_one import standing

MASS = {"H": 1.008, "C": 12.011, "Si": 28.086, "Ge": 72.63}
KB = 8.617333e-5  # eV/K
FORCE = 9.64853e-3  # \u00c5/fs² for 1 eV/\u00c5 on 1 Da
STEP = 0.5  # fs
FAR, NEAR = 2.9, 1.25  # from the tip of a taker to where its hydrogen was at rest, \u00c5
RUB = 0.02  # 1/fs


def bonded(it, i):
    """What an atom is bonded to: elements with numbers."""
    reach = lambda j: 1.35 if "H" in (it.names[i], it.names[j]) else 1.8 if it.names[i] == it.names[j] == "C" else 2.45
    far = np.linalg.norm(it.x - it.x[i], axis=1)
    return {j for j in range(len(it.names)) if j != i and far[j] < reach(j)}


def main():
    path, kind, out = sys.argv[1:4]
    key = dict(word.split("=") for word in sys.argv[4:])
    num = lambda name, usual: float(key.get(name, usual))
    dice, warm = np.random.default_rng(int(num("seed", 1))), KB * (num("celsius", 27) + 273.15)
    open(out, "w").close()

    names, x, held = tool_end(path)
    n = len(names)
    if num("below", 0):
        loaded, gives = standing(path), [1]
    else:
        outward = np.array([[-0.55, 0, -0.93], [0.55, 0, -0.93]])
        loaded, gives = Atoms(names + ["H", "H"], np.vstack([x, x[:2] + outward]), np.append(held, [False] * 2), 0), [0, 1]
    loaded.relax(small=0.02)
    atoms, places, fixed, groups, ways = loaded.names, loaded.x, list(loaded.held), [], []
    for k, give in enumerate(gives):
        way = unit(loaded.x[n + k] - loaded.x[give])
        side = unit(np.cross(way, [0, 1, 0.3]))
        more, shape, stiff = SLIM[kind]()
        tip = loaded.x[n + k] + (FAR + num("lag", 0) * k) * way
        groups.append(np.arange(len(atoms), len(atoms) + len(more)))
        atoms, fixed = atoms + more, fixed + stiff
        places = np.vstack([places, tip + shape @ np.stack([side, np.cross(way, side), way])])
        ways.append(way)
    it = Atoms(atoms, places, fixed, 0)
    takes = [int(group[0]) for group in groups]
    stiff = [group[it.held[group]] for group in groups]
    it.relax(small=0.05)

    mass = np.array([MASS[a] for a in it.names])[:, None]
    loose = ~it.held
    # Those that are bonded to a held atom are kept warm.
    bath = loose & (np.linalg.norm(it.x[:, None] - it.x[None][:, it.held], axis=2).min(axis=1) < 1.7)
    v = np.where(loose[:, None], dice.normal(size=it.x.shape) * np.sqrt(warm * FORCE / mass), 0.0)
    keep, kick = np.exp(-RUB * STEP), np.sqrt(1 - np.exp(-2 * RUB * STEP))
    speed = num("speed", 100) * 1e-5  # \u00c5/fs
    way_left = [FAR - NEAR + num("lag", 0) * k for k in range(len(gives))]
    begin = [it.x[group].copy() for group in stiff]
    _, slope = it.energy()
    # First they get warm where they are, then they come, and then they wait a little.
    settling, coming, waiting = 300, int(max(way_left) / speed), 500
    for step in range(int((settling + coming + waiting) / STEP)):
        time = step * STEP
        v = np.where(loose[:, None], v - 0.5 * STEP * FORCE * slope / mass, 0.0)
        it.x = it.x + 0.5 * STEP * v
        v[bath] = keep * v[bath] + kick * (dice.normal(size=v.shape) * np.sqrt(warm * FORCE / mass))[bath]
        it.x = it.x + 0.5 * STEP * v
        come = np.clip((time - settling) * speed, 0, None)
        for group, start, way, left in zip(stiff, begin, ways, way_left):
            it.x[group] = start - min(come, left) * way
        _, slope = it.energy()
        v = np.where(loose[:, None], v - 0.5 * STEP * FORCE * slope / mass, 0.0)
        if step % 50 == 0:
            it.write(out, f"{time / 1000:.3f} ps")
            on = [sorted(f"{it.names[j]}{j}" for j in bonded(it, k)) for k in (0, 1)]
            say(ps=round(time / 1000, 3), come=round(float(come), 2), pair=on, taken=[n + k in bonded(it, take) for k, take in enumerate(takes)])

    it.relax(small=0.04, steps=900)
    it.write(out, "cold")
    pair = it.x[1] - it.x[0]
    holders = it.x[3] - it.x[2]
    slant = np.degrees(np.arccos(min(1.0, abs(unit(pair) @ unit(holders)))))
    say(
        state="cold",
        hydrogens_gone=[n + k in bonded(it, take) for k, take in enumerate(takes)],
        hold=[it.distance(0, 2), it.distance(1, 3)],
        slant=round(float(slant)),
        # At a slant of some 26 degrees, it lies down by itself: that takes 0.04 eV.
        ready=bool(all(n + k in bonded(it, take) for k, take in enumerate(takes)) and pair @ pair < 1.4**2 and slant < 30 and max(min(it.distance(k, g) for g in (2, 3)) for k in (0, 1)) < 2.45 and not (bonded(it, 0) | bonded(it, 1)) - {0, 1, 2, 3}),
    )


if __name__ == "__main__":
    main()
