#!/usr/bin/env python3
"""Does germanium give its hydrogen to bare diamond C(110)? Fast quantum mechanics (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" give_hydrogen.py SURFACE.xyz OUT.xyz

SURFACE.xyz is what `lay_pair.py` writes for a bare face; its first frame is used, without the tool. Trimethylgermane stands in
for the tool. Prints what is gained, eV, when the first atom of a face gets a hydrogen, and when one does whose neighbours
have theirs already, and the energy along the way as the tool comes down.
"""

import sys

import numpy as np

from fast_quantum import Atoms, say

BOND = {"C": 1.09, "Ge": 1.54}
lines = open(sys.argv[1]).read().splitlines()
frame = [line.split() for line in lines[2 : 2 + int(lines[0])]]
surface = next(i for i, r in enumerate(frame) if r[0] == "Ge") - 2
names = [r[0] for r in frame[:surface]]
x = np.array([[float(v) for v in r[1:4]] for r in frame[:surface]])
near = lambda i, reach: [k for k in range(surface) if k != i and np.linalg.norm(x[k] - x[i]) < reach]
top = max(x[i][2] for i in range(surface) if names[i] == "C")
# Lower atoms keep their places, as in a crystal.
held = x[:, 2] < top - 2.2
open_ones = [i for i in range(surface) if names[i] == "C" and x[i][2] > top - 0.4 and len(near(i, 1.75)) == 3]
middle = x[open_ones].mean(axis=0)
place = min(open_ones, key=lambda i: np.linalg.norm(x[i] - middle))
neighbours = [k for k in near(place, 1.75) if k in open_ones]


def outwards(i):
    away = x[i] - np.mean([x[k] for k in near(i, 1.75)], axis=0)
    return away / np.linalg.norm(away)


def parity(atoms):
    return sum({"H": 1, "C": 6, "Ge": 32}[a] for a in atoms) % 2


def relaxed(atoms, places, fixed):
    it = Atoms(atoms, places, fixed, parity(atoms))
    return it.relax(small=0.04), it


# Germane with three methyl groups: hydrogen down.
angle = np.radians(109.5)
ring = [np.array([np.sin(angle) * np.cos(a), np.sin(angle) * np.sin(a), -np.cos(angle)]) for a in np.radians([0, 120, 240])]
tool, places = ["Ge"], [np.zeros(3)]
for arm in ring:
    tool.append("C"), places.append(1.96 * arm)
    side = np.cross(arm, [0, 0, 1.0])
    side /= np.linalg.norm(side)
    for turn in np.radians([60, 180, 300]):
        out = np.cos(turn) * side + np.sin(turn) * np.cross(arm, side)
        tool.append("H"), places.append(1.96 * arm + 1.09 * (0.33 * arm + 0.944 * out))
loaded, _ = relaxed(tool + ["H"], places + [np.array([0, 0, -1.54])], [False] * 14)
empty, _ = relaxed(tool, places, [False] * 13)
say(held_by_germanium=round(empty - loaded, 2), note="without the energy of a free hydrogen atom")

open(sys.argv[2], "w").close()
for name, before in (("first", []), ("with neighbours", neighbours)):
    caps = [x[i] + 1.09 * outwards(i) for i in before]
    atoms = names + ["H"] * len(caps)
    start = np.concatenate([x, np.reshape(caps, (-1, 3))])
    fixed = np.append(held, [False] * len(caps))
    bare, it = relaxed(atoms, start, fixed)
    given, _ = relaxed(atoms + ["H"], np.concatenate([it.x, [it.x[place] + 1.09 * outwards(place)]]), np.append(fixed, False))
    say(place=name, gained=round((given + empty) - (bare + loaded), 2))
