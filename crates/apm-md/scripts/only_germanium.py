#!/usr/bin/env python3
"""Can germanium do everything that gets tools ready? Fast quantum mechanics (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" only_germanium.py ../data/ridge_tool.txt gas|take OUT.xyz

gas:  Hydrogen comes as a gas, H2, on to the two germanium atoms of the empty tool. If they split it, the tool can put hydrogen
      on diamond, and nobody has to handle single atoms.
take: Another germanium with an open bond, here GeH3, takes the two hydrogens of acetylene off the tool that has it. If that
      works, nothing hungrier is needed, which would be hard to empty again.
Prints the energy along each way, eV, from where both are far apart. Everything is free to give way, and there is no heat.
"""

import sys

import numpy as np

from fast_quantum import Atoms, say, tool_end

names, places, fixed = tool_end(sys.argv[1])
what, OUT = sys.argv[2:4]
open(OUT, "w").close()
PAIR, TIP = 2, names[2:]
DOWN = np.array([0.0, 0.0, -1.0])


def tool(more, x, unpaired):
    """The end of the tool without its pair, and more atoms."""
    return Atoms(TIP + more, np.concatenate([places[PAIR:], x]) if more else places[PAIR:], np.append(fixed[PAIR:], [False] * len(more)), unpaired)


def lowest(make, choices):
    """Relaxes something with different numbers of unpaired electrons, and returns the best energy, and that structure."""
    tried = [(it.relax(), n, it) for n in choices for it in [make(n)]]
    return min(tried, key=lambda one: one[0])


ge = places[2:4]
middle, side = ge.mean(axis=0), (ge[1] - ge[0]) / np.linalg.norm(ge[1] - ge[0])
n = len(TIP)

if what == "gas":
    e_empty, spin, empty = lowest(lambda unpaired: tool([], None, unpaired), (0, 2))
    e_gas = Atoms("HH", [[0, 0, 0], [0, 0, 0.74]], [False] * 2, 0).relax(small=0.005)
    apart = e_empty + e_gas
    say(empty=round(e_empty, 3), unpaired=spin, germanium=empty.distance(0, 1), hydrogen=round(e_gas, 3))
    e, spin, done = lowest(lambda unpaired: tool(["H", "H"], ge + 1.53 * DOWN, unpaired), (0, 2))
    say(split=round(e - apart, 2), unpaired=spin, germanium_hydrogen=[done.distance(0, n), done.distance(1, n + 1)])
    done.write(OUT, "split")
    for unpaired in (0, 2):
        x = np.concatenate([empty.x, [middle + 3.6 * DOWN - 0.37 * side, middle + 3.6 * DOWN + 0.37 * side]])
        way = Atoms(TIP + ["H", "H"], x, np.append(fixed[PAIR:], [False] * 2), unpaired)
        steps = []
        for goal in np.arange(3.6, 0.85, -0.15):
            e = way.relax(spring=([n, n + 1], [0, 1], goal), steps=200, small=0.06)
            steps.append((round(float(goal), 2), round(e - apart, 2), way.distance(n, n + 1)))
            way.write(OUT, f"gas at {goal:.2f}, {unpaired} unpaired")
        say(way="H2 comes", unpaired=unpaired, distance_energy_and_length=steps, hill=max(e for _, e, _ in steps))
else:
    taker = lambda at, away: [at] + [at + 0.55 * away + 1.43 * turn for turn in around(away)]

    def around(away):
        """Three directions across this one."""
        u = np.cross(away, [0.0, 0.0, 1.0] if abs(away[2]) < 0.9 else [1.0, 0.0, 0.0])
        u /= np.linalg.norm(u)
        v = np.cross(away, u)
        return [np.cos(a) * u + np.sin(a) * v for a in (0.0, 2.0944, 4.1888)]

    germyl = Atoms(["Ge", "H", "H", "H"], taker(np.zeros(3), DOWN), [False] * 4, 1).relax(small=0.005)
    x = np.concatenate([taker(np.zeros(3), DOWN), [[0, 0, 1.53]]])
    germane = Atoms(["Ge", "H", "H", "H", "H"], x, [False] * 5, 0).relax(small=0.005)
    pair = places[:PAIR]
    caps = [pair[1] + 0.8 * side + 0.7 * DOWN, pair[0] - 0.8 * side + 0.7 * DOWN]
    loaded = {k: lowest(lambda unpaired: tool(["C", "C"] + ["H"] * k, np.concatenate([pair, caps[:k]]) if k else pair, unpaired), (1,) if k == 1 else (0, 2)) for k in (2, 1, 0)}
    say(first=round(loaded[1][0] + germane - loaded[2][0] - germyl, 2), second=round(loaded[0][0] + germane - loaded[1][0] - germyl, 2))
    for k in (2, 1):
        e0, _, start = loaded[k]
        cap = n + 1 + k
        carbon = min((n, n + 1), key=lambda c: np.linalg.norm(start.x[c] - start.x[cap]))
        away = (start.x[cap] - start.x[carbon]) / start.distance(cap, carbon)
        x = np.concatenate([start.x, taker(start.x[cap] + 3.2 * away, away)])
        way = Atoms(start.names + ["Ge", "H", "H", "H"], x, np.append(start.held, [False] * 4), 1 if k == 2 else 0)
        first, steps = len(start.names), []
        for goal in np.arange(3.2, 1.45, -0.12):
            e = way.relax(spring=([first], [cap], goal), steps=200, small=0.06)
            steps.append((way.distance(first, cap), round(e - e0 - germyl, 2), way.distance(cap, carbon)))
            way.write(OUT, f"hydrogen {3 - k}, germanium at {goal:.2f}")
        say(way=f"germanium takes hydrogen {3 - k}", distance_energy_and_bond=steps, hill=max(e for _, e, _ in steps))
