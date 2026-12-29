#!/usr/bin/env python3
"""Takes the second hydrogen off a tool from which the first has gone: what is left of the pair stands upright then. Fast quantum
mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" one_by_one.py TOOL.txt CH2|C2 OUT.xyz [DEEP]

The taker comes from below, along the bond of the hydrogen, 0.1 \u00c5 at a time, and waits where the hydrogen is as far from it as DEEP
says, \u00c5. Then the hydrogen goes over, held by a spring as in `hill.py`, and the taker leaves. At the end the pair lies down again.
"""

import sys

import numpy as np

from both_at_once import SLIM, unit
from fast_quantum import Atoms, say, tool_end
from hill import WAY, relax


def standing(path):
    """The tool from which one hydrogen has gone. One end of the pair holds on to both holders, and the other stands below it, with
    its hydrogen, which comes after the atoms of the tool."""
    names, x, held = tool_end(path)
    middle = x[2:4].mean(axis=0)
    upright = np.array([[0, 0, -1.55], [0, 0, -2.78], [0, 0, -3.85]]) + middle
    return Atoms(names + ["H"], np.vstack([upright[:2], x[2:], upright[2:]]), np.append(held, False), 1)


def main():
    path, kind, out = sys.argv[1:4]
    deep = float(sys.argv[4]) if len(sys.argv) > 4 else 1.7
    open(out, "w").close()
    one = standing(path)
    n = len(one.names) - 1
    e = one.relax(small=0.01, steps=1500)
    one.write(out, "one hydrogen")
    say(state="one hydrogen", energy=round(e, 3), hold=[one.distance(0, 2), one.distance(0, 3)], pair=one.distance(0, 1))

    way = unit(one.x[n] - one.x[1])
    side = unit(np.cross(way, [0, 1, 0.3]))
    more, shape, stiff = SLIM[kind]()
    tip = one.x[n] + 3.0 * way
    group = n + 1 + np.flatnonzero(stiff)
    it = Atoms(one.names + more, np.vstack([one.x, tip + shape @ np.stack([side, np.cross(way, side), way])]), [*one.held, *stiff], 0)
    jump = [(1, n, n + 1)]
    show = lambda: dict(left=it.distance(1, n), taken=it.distance(n, n + 1), hold=[it.distance(k, g) for k in (0, 1) for g in (2, 3)])
    far = it.relax(small=0.02, steps=900)
    it.write(out, "far")
    say(state="far", energy=0.0, **show())
    for step in range(1, int((3.0 - deep) / 0.1 + 0.5) + 1):
        it.x[group] -= 0.1 * way
        e = it.relax(small=0.02, steps=900)
        it.write(out, f"comes {0.1 * step:.1f}")
        say(state="comes", come=round(0.1 * step, 1), energy=round(e - far, 3), **show())
        if it.distance(n, n + 1) < 1.3:
            break
    else:
        for goal in WAY:
            e, _ = relax(it, jump, goal)
            it.write(out, f"goal {goal}")
            say(state="goes over", goal=goal, energy=round(e - far, 3), **show())
    for step in range(1, 9):
        it.x[group] += 0.25 * way
        e = it.relax(small=0.02, steps=900)
        it.write(out, f"leaves {0.25 * step:.2f}")
        say(state="leaves", come=round(0.25 * step, 2), energy=round(e - far, 3), **show())


if __name__ == "__main__":
    main()
