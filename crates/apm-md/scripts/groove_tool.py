#!/usr/bin/env python3
"""Ends for the tool that lays pairs which are meant to keep the pair flat, compared in fast quantum mechanics (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" groove_tool.py NAME OUT.xyz

A pair can stand up under the tool: one carbon then sits between the holding atoms, bonded to both, and the other one below
it. NAME is one of the ends in `ENDS`. For each, this prints, in eV:

    holds       what it takes to pull the bare pair off (the pair alone counts as zero, so only differences between tools count)
    stands      what the pair on the tool pays for standing up
    stands_h    the same with a hydrogen on every bond that would go to the surface: CH=CH lying, or C=CH2 standing
    holds_h     what it takes to pull CH=CH off as acetylene: the smaller, the better the tool lets go

All ends are pieces of a diamond face (001), drawn upside down: the holding atoms are the outermost layer.
"""

import sys

import numpy as np

import fast_quantum
from fast_quantum import Atoms, say

fast_quantum.NUMBER.update(O=8, S=16)
A = 3.567
D, RISE, BOND = A / 2**0.5, A / 4, A * 3**0.5 / 4
CAP = {"C": 1.09, "Ge": 1.54}


def lattice(shift):
    """Diamond with z along [001]. Atoms of layer 0 have bonds up along y, and open ones down along x."""
    span = range(-4, 5)
    sites = []
    for layer in range(6):
        # Every layer is moved by half a cell against the one below, by turns along y and along x.
        move = np.array([((layer // 2) % 2) * 0.5, (((layer + 1) // 2) % 2) * 0.5]) * D
        sites += [[i * D + move[0] + shift[0], j * D + move[1] + shift[1], layer * RISE] for i in span for j in span]
    return np.array(sites)


def cut(holding, others, shift):
    """The holding atoms and the carbons behind them, with hydrogen on whatever else they were bonded to."""
    sites = lattice(shift)
    find = lambda p: int(np.argmin(np.linalg.norm(sites - p, axis=1)))
    chosen = [find(p) for p in holding + others]
    assert len(set(chosen)) == len(chosen)
    for p, k in zip(holding + others, chosen):
        assert np.linalg.norm(sites[k] - p) < 0.05, f"no site at {p}"
    names = ["Ge"] * len(holding) + ["C"] * len(others)
    x = [sites[k] for k in chosen]
    held = [False] * len(chosen)
    for n, k in enumerate(chosen):
        for m in np.flatnonzero(np.abs(np.linalg.norm(sites - sites[k], axis=1) - BOND) < 0.05):
            if m in chosen:
                continue
            if n < len(holding) and sites[m][2] < sites[k][2]:
                continue
            away = (sites[m] - sites[k]) / BOND
            names.append("H"), x.append(sites[k] + away * CAP[names[n]]), held.append(True)
    return names, np.array(x), held


def top(names, x, held):
    """What is held: all hydrogens that stand for more diamond, and the highest carbons."""
    high = x[[n == "C" for n in names]][:, 2].max() - 0.1
    return np.array([h or (n == "C" and p[2] > high) for n, p, h in zip(names, x, held)])


def two():
    """The present tool: one pair of germanium atoms."""
    h = D / 2
    layers = [[s * h, t * h, RISE] for s in (-1, 1) for t in (-1, 1)]
    layers += [[s * D, t * h, 2 * RISE] for s in (-1, 0, 1) for t in (-1, 1)]
    layers += [[s * D, 0, 3 * RISE] for s in (-1, 0, 1)] + [[s * h, 0, 4 * RISE] for s in (-1, 1)]
    return cut([[-h, 0, 0], [h, 0, 0]], layers, (h, 0))


def four():
    """Two such pairs side by side. Each carbon is held by two atoms, one on either side of the groove."""
    h = D / 2
    layers = [[s * h, t * D, RISE] for s in (-1, 1) for t in (-1, 0, 1)]
    layers += [[0, t * D, 2 * RISE] for t in (-1, 0, 1)] + [[0, t * h, 3 * RISE] for t in (-1, 1)]
    return cut([[s * h, t * h, 0] for s in (-1, 1) for t in (-1, 1)], layers, (h, h))


def plug():
    """The present tool with an oxygen between two carbons right above the middle: no room to stand up."""
    names, x, held = two()
    h = D / 2
    above = [int(np.argmin(np.linalg.norm(x - [0, t * h, 2 * RISE], axis=1))) for t in (-1, 1)]
    for k in above:
        cap = [n for n in range(len(x)) if names[n] == "H" and np.linalg.norm(x[n] - x[k]) < 1.2]
        assert len(cap) == 1
        names.pop(cap[0]), held.pop(cap[0])
        x = np.delete(x, cap[0], axis=0)
    return names + ["O"], np.vstack([x, [0, 0, 2 * RISE - 0.75]]), held + [False]


def bridge(atom, high, more=()):
    """The present tool with something between its germanium atoms that keeps them apart. A pair that lies closes a ring of
    five with them, and one that stands a ring of four."""
    names, x, held = two()
    x = x.copy()
    x[:2, 0] *= 1.3
    return names + [atom] + ["H"] * len(more), np.vstack([x, [0, 0, high], *more]), held + [False] * (1 + len(more))


def wide():
    """Two germanium atoms two cells apart, each with a hydrogen on its outer side."""
    h = D / 2
    layers = [[s * D, t * h, RISE] for s in (-1, 1) for t in (-1, 1)]
    layers += [[s * h, t * h, 2 * RISE] for s in (-1, 1) for t in (-1, 1)]
    layers += [[s * h, 0, 3 * RISE] for s in (-1, 1)] + [[0, 0, 4 * RISE]]
    names, x, held = cut([[-D, 0, 0], [D, 0, 0]], layers, (0, 0))
    caps = [[s * (D + CAP["Ge"] * 0.8165), 0, -CAP["Ge"] * 0.5774] for s in (-1, 1)]
    return names + ["H", "H"], np.vstack([x, caps]), held + [False, False]


def cage():
    """Two germanium atoms at the ends of a cage of three bridges, as in the tools of Merkle and Freitas: two bridges are of
    the tool, and the pair is the third. Each germanium has three bonds to the tool, here one of them to hydrogen."""
    names, x = ["Ge", "Ge"], [[-1.55, 0, 0], [1.55, 0, 0]]
    for side in (-1, 1):
        for end in (-1, 1):
            carbon = np.array([0.78 * end, 1.55 * side, 0.95])
            names.append("C"), x.append(carbon)
            for way in ([0.3 * end, 0.95 * side, -0.3], [0.3 * end, 0.1 * side, 1.0]):
                names.append("H"), x.append(carbon + CAP["C"] * np.array(way) / np.linalg.norm(way))
    names += ["H", "H"]
    x += [[-3.0, 0, 0.4], [3.0, 0, 0.4]]
    loaded = Atoms(names + ["C", "C"], x + [[-0.62, 0, -1.75], [0.62, 0, -1.75]], [False] * (len(names) + 2), 0)
    loaded.relax(small=0.03)
    x = loaded.x[: len(names)] - loaded.x[:2].mean(axis=0)
    # The rest of the tool would hold it by the bonds that point up.
    return names, x, [n == "H" and p[2] > 1.2 for n, p in zip(names, x)]


ENDS = {
    "cage": cage,
    "two": two,
    "four": four,
    "plug": plug,
    "wide": wide,
    "bridge_o": lambda: bridge("O", 0.3),
    "bridge_s": lambda: bridge("S", 0.0),
    "bridge_c": lambda: bridge("C", 0.1, ([[0, -0.9, -0.5]], [[0, 0.9, -0.5]])),
}


def closest_hydrogens(names, x):
    h = x[[n == "H" for n in names]]
    return min(np.linalg.norm(p - q) for i, p in enumerate(h) for q in h[i + 1 :])


def main():
    name, out = sys.argv[1:3]
    open(out, "w").close()
    names, x, held = ENDS[name]()
    held = top(names, x, held) if name != "cage" else np.array(held)
    germanium = [k for k, n in enumerate(names) if n == "Ge"]
    say(end=name, atoms={s: names.count(s) for s in sorted(set(names))}, closest_hydrogens=round(closest_hydrogens(names, x), 2))

    def best(tag, more, places, small=0.04):
        """The lower of both spin states, relaxed."""
        atoms, start = names + more, np.vstack([x, places]) if len(more) else x
        # Off any symmetric place, where it might balance on a ridge.
        start = start + np.where(np.append(held, [False] * len(more))[:, None], 0.0, np.random.default_rng(1).normal(size=start.shape) * 0.05)
        fixed = np.append(held, [False] * len(more))
        results = []
        even = sum(fast_quantum.NUMBER[a] for a in atoms) % 2 == 0
        for unpaired in ((0, 2) if even else (1,)):
            it = Atoms(atoms, start, fixed, unpaired)
            results.append((it.relax(small=small, steps=500), unpaired, it))
        e, unpaired, it = min(results, key=lambda r: r[0])
        it.write(out, tag)
        if tag == "lying":
            # For trials: element, part and place, from the middle of the pair.
            n = len(names)
            middle = it.x[n:].mean(axis=0)
            with open(out.replace(".xyz", ".end"), "w") as file:
                for k in [n, n + 1, *range(n)]:
                    part = "pair" if k >= n else "tool" if held[k] else "free"
                    print(it.names[k], part, *np.round(it.x[k] - middle, 4), file=file)
        n = len(names)
        near = lambda k: [f"{it.names[m]}{m}:{it.distance(k, m)}" for m in range(len(it.names)) if m != k and it.distance(k, m) < 2.45 and it.names[m] != "H"]
        say(state=tag, energy=round(e, 3), unpaired=unpaired, germanium=[it.distance(germanium[0], k) for k in germanium[1:]], first=near(n) if more else [], second=near(n + 1) if more else [])
        return e

    empty = best("empty", [], [])
    reach = max(np.abs(x[germanium][:, 0]))
    drop = {"four": 1.0, "wide": 0.9, "cage": 1.75}.get(name, 1.5)
    lying = [[-0.62, 0, -drop], [0.62, 0, -drop]]
    upper = 0.8
    standing = [[0, 0, -upper], [0, 0, -upper - 1.27]]
    e = {
        "lying": best("lying", ["C", "C"], lying),
        "standing": best("standing", ["C", "C"], standing),
        "lying_h": best("lying, on two bonds", ["C", "C", "H", "H"], lying + [[-1.2, 0, -drop - 0.9], [1.2, 0, -drop - 0.9]]),
        "standing_h": best("standing, on two bonds", ["C", "C", "H", "H"], standing + [[-0.93, 0, -upper - 1.85], [0.93, 0, -upper - 1.85]]),
    }
    gas = Atoms("CCHH", [[0, 0, -0.6], [0, 0, 0.6], [0, 0, -1.67], [0, 0, 1.67]], [False] * 4, 0).relax(small=0.005)
    say(
        end=name,
        holds=round(empty - e["lying"], 2),
        stands=round(e["standing"] - e["lying"], 2),
        holds_h=round(empty + gas - e["lying_h"], 2),
        stands_h=round(e["standing_h"] - e["lying_h"], 2),
    )


main()
