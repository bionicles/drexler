#!/usr/bin/env python3
"""How the tool that lays pairs gets its next one, in fast quantum mechanics (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" recharge.py ../data/ridge_tool.txt OUT.xyz [OUT.json]

1. Acetylene comes down on the two germanium atoms of the empty tool, and bonds to both.
2. Something that takes hydrogen, here an ethynyl radical HCC, takes one of its hydrogens, and then the other.
What is left is the loaded tool. Prints the energy along each way, eV, and writes the relaxed structures. The second file is
for the page's test bench: all atoms along these ways, and the energy from where the empty tool and the molecules are apart.
"""

import json
import sys

import numpy as np

from fast_quantum import Atoms, say

rows = [line.split() for line in open(sys.argv[1]) if not line.startswith("#")]
rows = [r for r in rows if r[1] != "rest"]
names = [r[0] for r in rows]
places = np.array([[float(v) for v in r[2:5]] for r in rows])
fixed = np.array([r[1] == "cut" for r in rows])
PAIR, GE = [0, 1], [2, 3]

OUT = sys.argv[2]
open(OUT, "w").close()
start = lambda atoms, x, unpaired: Atoms(atoms, x, np.append(fixed[2:], [False] * (len(atoms) - len(rows) + 2)), unpaired)

# The molecules alone.
line = lambda *z: [[0, 0, v] for v in z]
gas = {}
for name, atoms, z, unpaired in (("HCCH", "CCHH", (-0.6, 0.6, -1.67, 1.67), 0), ("HCC", "CCH", (-0.6, 0.6, -1.67), 1)):
    molecule = Atoms(atoms, line(*z), [False] * len(atoms), unpaired)
    gas[name] = molecule.relax(small=0.005)
say(gas=gas)

# The empty tool.
empty = {}
for unpaired in (0, 2):
    tool = start(names[2:], places[2:], unpaired)
    empty[unpaired] = tool.relax()
    say(empty_tool=round(empty[unpaired], 3), unpaired=unpaired, germanium=tool.distance(0, 1))
    if unpaired == min(empty, key=empty.get):
        best = tool
best.write(OUT, "empty")
nothing = min(empty.values())

# The loaded tool, and with one and two hydrogens.
ge = places[GE]
out = np.array([0, 0, -1.0])
along = (ge[1] - ge[0]) / np.linalg.norm(ge[1] - ge[0])
pair = places[PAIR]
loaded = {}
for hydrogens in (0, 1, 2):
    atoms = names[2:] + ["C", "C"] + ["H"] * hydrogens
    caps = [pair[1] + 0.8 * along + 0.7 * out, pair[0] - 0.8 * along + 0.7 * out][:hydrogens]
    results = {}
    for unpaired in ((0, 2) if hydrogens != 1 else (1,)):
        tool = start(atoms, np.concatenate([places[2:], pair] + ([caps] if caps else [])), unpaired)
        results[unpaired] = (tool.relax(), tool)
    unpaired, (e, tool) = min(results.items(), key=lambda item: item[1][0])
    loaded[hydrogens] = (e, tool)
    n = len(names) - 2
    say(hydrogens=hydrogens, energy=round(e, 3), unpaired=unpaired, other=[round(r[0], 3) for r in results.values()], germanium_carbon=[tool.distance(0, n), tool.distance(1, n + 1)], carbon=tool.distance(n, n + 1), germanium=tool.distance(0, 1))
    tool.write(OUT, f"{hydrogens} hydrogens")
say(
    acetylene_bonds=round(loaded[2][0] - nothing - gas["HCCH"], 2),
    first_hydrogen=round(loaded[1][0] + gas["HCCH"] - loaded[2][0] - gas["HCC"], 2),
    second_hydrogen=round(loaded[0][0] + gas["HCCH"] - loaded[1][0] - gas["HCC"], 2),
)

film = []


def record(name, way, steps, before):
    """Keeps a way for the page: how far apart, how much energy, and where all atoms are, seen from the germanium."""
    distances, energies = zip(*steps)
    middle = [x[[0, 1]].mean(axis=0) for x in way.seen]
    places = [np.round(x - m, 2).ravel().tolist() for x, m in zip(way.seen, middle)]
    film.append({"name": name, "atoms": way.names, "apart": distances, "energy": [round(e + before, 2) for e in energies], "places": places})


# How acetylene gets there: from far away to its place, with everything else free to give way.
n = len(names) - 2
centre = best.x[[0, 1]].mean(axis=0)
side = (best.x[1] - best.x[0]) / np.linalg.norm(best.x[1] - best.x[0])
for unpaired in (0, 2):
    molecule = [centre + 4.2 * out - 0.6 * side, centre + 4.2 * out + 0.6 * side, centre + 4.2 * out - 1.67 * side, centre + 4.2 * out + 1.67 * side]
    way = start(names[2:] + ["C", "C", "H", "H"], np.concatenate([best.x, molecule]), unpaired)
    profile, way.seen = [], []
    for goal in np.arange(4.2, 1.55, -0.15):
        e = way.relax(spring=([n, n + 1], [0, 1], goal), steps=250, small=0.06)
        profile.append((round(float(np.linalg.norm(way.x[[n, n + 1]].mean(axis=0) - way.x[[0, 1]].mean(axis=0))), 2), round(e - nothing - gas["HCCH"], 2)))
        way.seen.append(way.x.copy())
        way.write(OUT, f"acetylene at {goal:.2f}, {unpaired} unpaired")
    if not unpaired:
        record("Acetylene comes", way, profile, 0.0)
    say(way="acetylene comes", unpaired=unpaired, steps=profile, barrier=max(e for _, e in profile))

# How a radical takes the first hydrogen: HCC comes straight on to it.
for hydrogens in (2, 1):
    e0, tool = loaded[hydrogens]
    cap = n + 1 + hydrogens
    carbon = min((n, n + 1), key=lambda c: np.linalg.norm(tool.x[c] - tool.x[cap]))
    away = (tool.x[cap] - tool.x[carbon]) / np.linalg.norm(tool.x[cap] - tool.x[carbon])
    radical = [tool.x[cap] + d * away for d in (2.6, 3.8, 4.87)]
    first = len(tool.names)
    way = start(tool.names + ["C", "C", "H"], np.concatenate([tool.x, radical]), 1 if hydrogens == 2 else 0)
    profile, way.seen = [], []
    for goal in np.arange(2.6, 1.0, -0.15):
        e = way.relax(spring=([first], [cap], goal), steps=200, small=0.06)
        profile.append((way.distance(first, cap), round(e - e0 - gas["HCC"], 2)))
        way.seen.append(way.x.copy())
        way.write(OUT, f"hydrogen {3 - hydrogens} at {goal:.2f}")
    # From the empty tool and all molecules apart.
    record(f"Hydrogen {3 - hydrogens} goes", way, profile, e0 - nothing - gas["HCCH"] + (gas["HCCH"] - gas["HCC"]) * (2 - hydrogens))
    say(way=f"hydrogen {3 - hydrogens} goes", steps=profile, barrier=max(e for _, e in profile))
if len(sys.argv) > 3:
    json.dump(film, open(sys.argv[3], "w"), separators=(",", ":"))
