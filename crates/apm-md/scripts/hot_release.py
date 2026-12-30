#!/usr/bin/env python3
"""Two germanium atoms side by side, as in our tool, with a hydrogen on each: how high is the hill over which both leave as a molecule?
Fast quantum mechanics; `check_pair.py` for the accurate energies.

    uv run --python 3.11 --with tblite --with "numpy<2.3" hot_release.py ../data/ridge_tool.txt OUT.xyz straight|around

Straight: the two hydrogens are drawn together, 0.15 \u00c5 at a time, then to the length of a molecule, and that is pulled away. Around:
one of them first goes over to the other germanium, and both leave from there. From the highest place of each part, the way is
improved to the exact pass, as in `landscape.py`. Prints energies in eV, measured from the start, and how long it
takes for all but one in ten million to have let go, at several temperatures.
"""

import sys

import numpy as np

from fast_quantum import Atoms, say, tool_end
from landscape import K, PLANCK, climb, curvature, shaking, vibrations


def main():
    path, out = sys.argv[1:3]
    open(out, "w").close()
    names, x, held = tool_end(path)
    names, x, held = names[2:], x[2:], held[2:]  # without the pair
    middle = x[:2].mean(axis=0)
    hydrogens = [g + np.array([0.35 * (g - middle)[0], 0.35 * (g - middle)[1], -1.5]) for g in x[:2]]
    n = len(names)
    it = Atoms(names + ["H", "H"], np.vstack([x, hydrogens]), np.append(held, [False] * 2), 0)
    it.method.set("accuracy", 0.1)
    start = it.relax(small=0.01, steps=1500)
    it.write(out, "start")
    show = lambda: dict(HH=it.distance(n, n + 1), GeH=[it.distance(0, n), it.distance(1, n + 1)], GeGe=it.distance(0, 1))
    say(state="start", **show())
    still = vibrations(it, curvature(it))

    def draw(a, b, goals, done):
        """Draws two atoms together until `done`. Returns the highest energy on the way, the place, and where the way leads there."""
        top, at, before = -9.0, None, it.x.copy()
        for goal in goals:
            e = it.relax(spring=([a], [b], goal), small=0.05, steps=200) - start
            it.write(out, f"drawn {a}-{b} {goal:.2f}")
            say(state="drawn", goal=round(float(goal), 2), energy=round(e, 3), **show())
            if e > top:
                top, at, onwards = e, it.x.copy(), it.x - before
            before = it.x.copy()
            if done():
                break
        return top, at, onwards

    def cross(top, at, onwards, what):
        """The exact pass near there, and how fast it is crossed."""
        it.x = at.copy()
        if not climb(it, along=onwards):
            return say(state=what, found=False, at_most=round(top, 2))
        hill, quanta = it.energy()[0] - start, vibrations(it, curvature(it))
        it.write(out, f"pass: {what}")
        say(state=what, energy=round(hill, 3), ways_down=int((quanta < -0.003).sum()), **show())
        for celsius in (75, 300, 400, 500, 600):
            warmth = K * (celsius + 273.15)
            free = hill + shaking(quanta[1:], warmth) - shaking(still, warmth)
            rate = warmth / PLANCK * np.exp(-free / warmth)
            say(celsius=celsius, free=round(free, 2), per_second=f"{rate:.1e}", seconds_for_all=f"{np.log(1e7) / rate:.1e}")

    passes = []
    if sys.argv[3] == "around":
        both_on_one = lambda: it.distance(0, n + 1) < 1.65
        far = it.distance(0, n + 1)
        passes.append((*draw(0, n + 1, np.arange(far - 0.2, 1.45, -0.2), both_on_one), "over to the other one"))
        e = it.relax(small=0.02, steps=600) - start
        it.write(out, "both on one")
        say(state="both on one", energy=round(e, 3), **show())
    is_molecule = lambda: min(it.distance(g, h) for g in (0, 1) for h in (n, n + 1)) > 2.3
    passes.append((*draw(n, n + 1, [*np.arange(it.distance(n, n + 1) - 0.15, 0.9, -0.15), 0.78], is_molecule), "leave together"))
    away = it.x[[n, n + 1]].mean(axis=0) - it.x[:2].mean(axis=0)
    it.x[[n, n + 1]] += 2.5 * away / np.linalg.norm(away)
    e = it.relax(small=0.02, steps=800) - start
    it.write(out, "gone")
    say(state="gone", energy=round(e, 3), **show())
    for one in passes:
        cross(*one)


if __name__ == "__main__":
    main()
