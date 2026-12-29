#!/usr/bin/env python3
"""Follows hydrogens on their jump from a tool to its takers, and finds the top of the hill. Fast quantum mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" hill.py TOOL.txt CH2|C2 IN.xyz FRAME OUT.xyz first|second|both

IN.xyz comes from `both_at_once.py`, and FRAME is one where the hydrogens have yet to jump. How far a jump has come is the way to
the carbon that a hydrogen leaves, less that to the one which takes it. Springs hold that, and everything else gives way. The other
hydrogen goes as it likes. Fast quantum mechanics finds the shape of a hill well, but not its height: ask `check_pair.py` for that.
"""

import sys

import numpy as np

from both_at_once import SLIM
from fast_quantum import Atoms, say, tool_end

SPRING = 30.0  # eV/Å²
WAY = (-0.8, -0.65, -0.5, -0.35, -0.2, -0.05, 0.1, 0.3)


def frame(path, number):
    """Elements and places in a frame of a file whose frames may have different numbers of atoms."""
    lines, at = open(path).read().split("\n"), 0
    for _ in range(number):
        at += int(lines[at]) + 2
    rows = [line.split() for line in lines[at + 2 : at + 2 + int(lines[at])]]
    return [row[0] for row in rows], np.array([[float(v) for v in row[1:4]] for row in rows])


def relax(it, jumps, goal, small=0.03, steps=600):
    """Relaxes with the jumps held where they are to be. Returns the energy without the springs."""
    v, dt, mix, good = np.zeros_like(it.x), 0.1, 0.1, 0
    for _ in range(steps):
        e, slope = it.energy()
        slope = slope.copy()
        for give, h, take in jumps:
            back, on = it.x[h] - it.x[give], it.x[h] - it.x[take]
            far = [np.linalg.norm(back), np.linalg.norm(on)]
            pull = SPRING * (far[0] - far[1] - goal)
            slope[h] += pull * (back / far[0] - on / far[1])
            slope[give] -= pull * back / far[0]
            slope[take] += pull * on / far[1]
        f = np.where(it.held[:, None], 0.0, -slope)
        worst = np.linalg.norm(f, axis=1).max()
        if worst < small:
            break
        if (f * v).sum() > 0:
            v = (1 - mix) * v + mix * f * np.linalg.norm(v) / np.linalg.norm(f)
            good += 1
            if good > 4:
                dt, mix = min(1.15 * dt, 0.3), 0.99 * mix
        else:
            v, dt, mix, good = np.zeros_like(v), 0.5 * dt, 0.1, 0
        v = v + dt * f
        move = dt * v
        it.x = it.x + move * min(1.0, 0.1 / max(np.linalg.norm(move, axis=1).max(), 1e-9))
    return e, worst


def main():
    tool, kind, source, number, out, which = sys.argv[1:7]
    open(out, "w").close()
    names, x = frame(source, int(number))
    held, stiff = tool_end(tool)[2], SLIM[kind]()[2]
    n, m = len(held), len(stiff)
    assert len(names) == n + 2 + 2 * m, "a tool, two hydrogens and two takers"
    all_jumps = [(k, n + k, n + 2 + m * k) for k in (0, 1)]
    jumps = {"first": all_jumps[:1], "second": all_jumps[1:], "both": all_jumps}[which]
    it = Atoms(names, x, [*held, False, False, *stiff, *stiff], 0)
    show = lambda: dict(
        left=[it.distance(give, h) for give, h, _ in all_jumps], taken=[it.distance(h, take) for _, h, take in all_jumps]
    )
    before = it.relax(small=0.03)
    it.write(out, "before")
    say(goal=None, energy=round(before, 3), takers=[take for _, _, take in all_jumps], **show())
    for goal in WAY:
        e, worst = relax(it, jumps, goal)
        it.write(out, f"goal {goal}")
        say(goal=goal, energy=round(e - before, 3), worst=round(float(worst), 2), **show())


if __name__ == "__main__":
    main()
