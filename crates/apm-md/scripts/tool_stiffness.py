#!/usr/bin/env python3
"""How stiff a tool is sideways, in quantum chemistry (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" tool_stiffness.py ridge_tip.txt ["sizes" or names]

Each tool is held where it would go on, and what it carries is pushed aside by up to 0.15 Å while everything else
settles. The energy grows with the square of the distance; the stiffness is what that says, in N/m, along the softest
and the stiffest direction. Real tools are longer, and bend a little more.

    post    one carbon with two hydrogens on one germanium atom, (CH3)3Ge-CH2
    ridge   two carbons between two germanium atoms in a ridge of diamond, cut so many shells of atoms behind them.
            From four shells on, a larger piece gives the same
"""

import sys

import numpy as np
from tblite.interface import Calculator

HARTREE, BOHR = 27.211386, 0.529177
NUMBER = {"H": 1, "C": 6, "Ge": 32}
NEWTON_PER_METRE = 16.0218  # 1 eV/Å²


def post():
    """The carbons of the three methyls are held."""
    tilt = np.radians(109.47)
    around = np.radians([0, 120, 240])
    legs = np.stack([np.sin(tilt) * np.cos(around), np.sin(tilt) * np.sin(around), -np.cos(tilt) * np.ones(3)], 1)
    symbols, x, held = ["Ge", "C"], [[0, 0, 0], [0, 0, -1.93]], [False, False]
    for s in (-1, 1):
        symbols.append("H"), x.append([s * 0.92, 0, -2.45]), held.append(False)
    for leg in legs:
        symbols.append("C"), x.append(1.95 * leg), held.append(True)
        side = np.cross(leg, [0, 0, 1])
        side /= np.linalg.norm(side)
        for turn in np.radians([0, 120, 240]):
            out = np.cos(turn) * side + np.sin(turn) * np.cross(leg, side)
            symbols.append("H"), x.append(1.95 * leg + 0.36 * leg + 1.03 * out), held.append(False)
    return symbols, np.array(x), np.array(held), [1]


def ridge(file, shells):
    """The tip that lay_pair.py uses, cut so many shells of atoms behind the germanium atoms."""
    rows = [r.split() for r in open(file).read().split("FRAME")[1].splitlines()[1:]]
    rows = [r for r in rows if r[1] in ("G", "T")]
    tip, kind = np.array([[float(v) for v in r[2:5]] for r in rows]), [r[0] for r in rows]
    hold = [i for i, r in enumerate(rows) if r[1] == "G"]
    reach = lambda i, k: 1.3 if "H" in (kind[i], kind[k]) else 1.85
    bonded = lambda i: [k for k in range(len(rows)) if k != i and np.linalg.norm(tip[k] - tip[i]) < reach(i, k)]
    chosen = set(hold)
    for _ in range(shells):
        chosen |= {k for i in chosen for k in bonded(i) if kind[k] == "C"}
    order = sorted(chosen)
    middle, top = tip[hold].mean(axis=0), max(tip[i][2] for i in chosen)
    symbols, x, held = ["C", "C"], [[-0.65, 0, -1.95], [0.65, 0, -1.95]], [False, False]
    for i in order:
        symbols.append("Ge" if i in hold else "C"), x.append(tip[i] - middle), held.append(tip[i][2] > top - 0.6)
        for k in bonded(i):
            if k not in chosen:
                d = tip[k] - tip[i]
                cap = 1.54 if i in hold else 1.09
                symbols.append("H"), x.append(tip[i] + d / np.linalg.norm(d) * cap - middle), held.append(kind[k] != "H")
    return symbols, np.array(x), np.array(held), [0, 1]


def settle(symbols, x, free, steps=600):
    """Relaxes the free coordinates; returns energy (eV), positions and the largest force."""
    numbers = np.array([NUMBER[s] for s in symbols])
    method = Calculator("GFN2-xTB", numbers, x / BOHR, uhf=int(numbers.sum() % 2))
    method.set("verbosity", 0)

    def energy(x):
        method.update(x / BOHR)
        result = method.singlepoint()
        return result.get("energy") * HARTREE, result.get("gradient") * HARTREE / BOHR

    x, v, dt, good = x.copy(), np.zeros_like(x), 0.1, 0
    for _ in range(steps):  # FIRE
        e, slope = energy(x)
        force = np.where(free, -slope, 0.0)
        worst = np.abs(force).max()
        if worst < 0.004:
            break
        power = (force * v).sum()
        if power > 0:
            v = 0.9 * v + 0.1 * force * np.linalg.norm(v) / np.linalg.norm(force)
            good += 1
            dt = min(dt * 1.1, 0.3) if good > 5 else dt
        else:
            v, dt, good = np.zeros_like(x), dt * 0.5, 0
        v += dt * force
        move = dt * v
        x += move * min(1.0, 0.1 / max(np.abs(move).max(), 1e-9))
    return e, x, worst


def stiffness(symbols, x, held, load):
    free = np.repeat(~held[:, None], 3, axis=1)
    rest, x, worst = settle(symbols, x, free)
    ways = [np.array([np.cos(a), np.sin(a), 0]) for a in np.radians([0, 45, 90, 135])]
    results = []
    for way in ways:
        energies = []
        for push in (-0.15, 0.15):
            y, bound = x.copy(), free.copy()
            y[load] += push * way
            bound[load, :2] = False  # it may still rise and sink
            energies.append(settle(symbols, y, bound)[0] - rest)
        results.append(2 * np.mean(energies) / 0.15**2 * NEWTON_PER_METRE)
    return results, worst


def tools(file):
    yield "post", post()
    size = 0
    for shells in range(3, 9):
        tool = ridge(file, shells)
        if len(tool[0]) == size:
            break
        size = len(tool[0])
        yield f"ridge {shells}", tool


only = sys.argv[2:]
for name, tool in tools(sys.argv[1]):
    if only and only != ["sizes"] and name not in only:
        continue
    print(f"{name}: {len(tool[0])} atoms, {sum(tool[2])} held", flush=True)
    if only != ["sizes"]:
        results, worst = stiffness(*tool)
        print(f"{name}: N/m at 0, 45, 90, 135 degrees:", [round(float(r), 1) for r in results], f"(largest force left {worst:.3f} eV/Å)", flush=True)
