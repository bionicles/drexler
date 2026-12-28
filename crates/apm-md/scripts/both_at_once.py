#!/usr/bin/env python3
"""Two takers pull both hydrogens off a caged tool that has taken up acetylene, at the same moment. Fast quantum mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" both_at_once.py ../data/cage_end.txt Ge|Si C|Si|Ge|CH2|C2 OUT.xyz [DEEP LATE]

The second argument is what holds the pair in the tool, and the third what takes the hydrogens: an atom with an open bond, on
three carbon atoms that are held. With CH2, it is a carbon with two hydrogens on a single stalk, which is slimmer. With C2, it is a
pair of carbon atoms with a triple bond, upright on a third one: the slimmest, and the greediest. Each taker comes along the bond
between carbon and hydrogen, 0.1 Å at a time, DEEP steps far, and goes away again. The second one is LATE Å behind. Everything
gives way but the ends of the tool and of the takers.

Prints for every step how far they have come, Å; the energy, eV; how hard each of them is pushed back, nN; and how far each
hydrogen is from the carbon that it leaves, and from the atom that takes it. Then what is left of the tool.
"""

import sys

import numpy as np

from fast_quantum import Atoms, say, tool_end

PUSH = 1.602177  # nN for 1 eV/Å
GERMANIUM_OR = {"Ge": 1.0, "Si": 0.955}
REACH = {"C": 1.54, "Si": 1.87, "Ge": 1.96}


def unit(v):
    return v / np.linalg.norm(v)


def stalk():
    """A slim taker: a carbon with an open bond and two hydrogens, on one carbon atom that leans away, towards +x."""
    up = lambda turn: np.array([8**0.5 * np.cos(turn), 8**0.5 * np.sin(turn), 1]) / 3
    post = 1.54 * up(0)
    side = unit(np.cross(post, [0, 0, 1]))
    over = np.cross(unit(post), side)
    feet = [post + 1.54 / 3 * (unit(post) + 8**0.5 * (np.cos(way) * over + np.sin(way) * side)) for way in np.arange(3) * 2 * np.pi / 3]
    names, places = ["C", "H", "H", "C", "H", "H", "H"], [np.zeros(3), 1.09 * up(2 * np.pi / 3), 1.09 * up(-2 * np.pi / 3), post]
    places += [post + 1.09 / 1.54 * (foot - post) for foot in feet]
    return names, np.array(places), [False, False, False, True, True, True, True]


def needle():
    """The slimmest taker: two carbon atoms with a triple bond, the lower one with an open bond, upright on a third one."""
    foot = np.array([0, 0, 1.21 + 1.46])
    ways = np.arange(3) * 2 * np.pi / 3
    hydrogens = [foot + 1.09 / 3 * np.array([8**0.5 * np.cos(way), 8**0.5 * np.sin(way), 1]) for way in ways]
    return ["C", "C", "C", "H", "H", "H"], np.array([np.zeros(3), [0, 0, 1.21], foot, *hydrogens]), [False] * 2 + [True] * 4


def taker(element):
    """Its atoms from its tip, whose open bond points down, and which of them are held."""
    if element in SLIM:
        return SLIM[element]()
    names, places, held = [element], [np.zeros(3)], [False]
    for turn in np.arange(3) * 2 * np.pi / 3:
        out = np.array([8**0.5 * np.cos(turn), 8**0.5 * np.sin(turn), 1]) / 3
        side = unit(np.cross(out, [0, 0, 1]))
        over = np.cross(out, side)
        carbon = REACH[element] * out
        names.append("C"), places.append(carbon), held.append(True)
        for way in np.arange(3) * 2 * np.pi / 3:
            names.append("H"), held.append(False)
            places.append(carbon + 1.09 / 3 * (out + 8**0.5 * (np.cos(way) * over + np.sin(way) * side)))
    return names, np.array(places), held


SLIM = {"CH2": stalk, "C2": needle}


def main():
    path, holder, hungry, out = sys.argv[1:5]
    deep = int(sys.argv[5]) if len(sys.argv) > 5 else 22
    late = float(sys.argv[6]) if len(sys.argv) > 6 else 0.1
    open(out, "w").close()
    names, x, held = tool_end(path)
    # In this file, what the rest of the tool holds is called "tool".
    held = held | np.array([line.split()[1] == "tool" for line in open(path) if not line.startswith("#")])
    names = [holder if n == "Ge" else n for n in names]
    x[:2] *= GERMANIUM_OR[holder]
    outward = np.array([[-0.55, 0, -0.93], [0.55, 0, -0.93]])
    loaded = Atoms(names + ["H", "H"], np.vstack([x, x[:2] + outward]), np.append(held, [False] * 2), 0)
    at_rest = loaded.relax(small=0.01)
    loaded.write(out, "loaded")
    n = len(names)
    say(state="loaded", pair=loaded.distance(0, 1), held_by=[loaded.distance(k, 2 + m) for k in (0, 1) for m in (0, 1)])

    atoms, places, fixed, groups, ways, tips = loaded.names, loaded.x, list(loaded.held), [], [], []
    for k in (0, 1):
        way = unit(loaded.x[n + k] - loaded.x[k])
        # Its first arm leans up and outwards, away from the other taker.
        side = unit(np.array([way[0], 0, 0]) - way[0] ** 2 * way) if hungry in SLIM else unit(np.cross(way, [0, 1, 0.3]))
        more, shape, stiff = taker(hungry)
        start = loaded.x[n + k] + (3.4 + late * k) * way
        tips.append(len(atoms))
        groups.append(len(atoms) + np.flatnonzero(stiff))
        atoms, fixed = atoms + more, fixed + stiff
        places = np.vstack([places, start + shape @ np.stack([side, np.cross(way, side), way])])
        ways.append(way)
    both = Atoms(atoms, places, fixed, 0)
    base = both.x.copy()
    far = None
    for step in [*range(deep + 1), *range(deep - 1, -9, -1)]:
        for group, way in zip(groups, ways):
            both.x[group] = base[group] - 0.1 * step * way
        e = both.relax(small=0.02, steps=900)
        far = e if far is None else far
        slope = both.energy()[1]
        both.write(out, f"step {step}")
        say(
            come=round(0.1 * step, 1),
            energy=round(e - far, 3),
            push=[round(PUSH * float(slope[g].sum(axis=0) @ -w), 2) for g, w in zip(groups, ways)],
            left=[both.distance(k, n + k) for k in (0, 1)],
            taken=[both.distance(tip, n + k) for k, tip in enumerate(tips)],
        )
    ready = Atoms(names, both.x[:n], held, 0)
    say(
        state="what is left",
        energy=round(ready.relax(small=0.01), 3),
        loaded=round(at_rest, 3),
        pair=ready.distance(0, 1),
        held_by=[ready.distance(k, 2 + m) for k in (0, 1) for m in (0, 1)],
    )


if __name__ == "__main__":
    main()
