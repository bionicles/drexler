#!/usr/bin/env python3
"""What can a loaded tool do by itself while it waits? Its states are the valleys of the energy, and its transitions the passes between
them. Fast quantum mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" landscape.py ../data/ridge_tool.txt pair|acetylene OUT.xyz [key=value...]

    holder=Si           what holds the pair, instead of germanium
    cap=1               a hydrogen on each holder, which has only three bonds otherwise
    only=WORDS          only the moves whose names begin like that, such as "forms C"
    part=0/2            every second move, from the first on: for two runs at the same time

From the loaded state, every bond near the pair is broken once, and every bond that could form there is drawn together. Where that
climbs less than TOO_HIGH, the way over is improved to the exact pass: a place without force where the energy falls in one direction
only. From there it is let go to both sides, which shows the valleys that the pass joins. The second derivatives of the energy
(Hessians) in the valley and on the pass give the rate, by transition state theory with the zero-point motion of the atoms, and
Wigner's correction for tunnelling.

Limits. Drawing one bond at a time does not find a way that needs two at once, apart from the pair leaving as a whole. What has no pass,
because it climbs all the way, gets the usual attempts of kT/h, and a loose end can do better than that by a factor of 10 to 1000.
And GFN2 has been wrong by 0.5 eV about one of our hills: whatever comes close to a limit needs `check_pair.py`.
"""

import sys

import numpy as np

from fast_quantum import Atoms, say, tool_end

TOO_HIGH = 2.0  # eV: nobody waits for that
BOND = {"CC": 1.75, "CH": 1.35, "CGe": 2.35, "GeH": 1.8, "HH": 0.95, "GeGe": 2.8, "CSi": 2.25, "HSi": 1.75, "SiSi": 2.7}
LENGTH = {"CC": 1.45, "CH": 1.1, "CGe": 1.97, "GeH": 1.55, "HH": 0.76, "GeGe": 2.5, "CSi": 1.87, "HSi": 1.48, "SiSi": 2.35}
MASS = {"H": 1.008, "C": 12.011, "Si": 28.085, "Ge": 72.63}
K, PLANCK = 8.617333e-5, 4.135668e-15  # eV/K, eV s
QUANTUM = 0.0646541  # eV, of a vibration with 1 eV/(\u00c5\u00b2 u)
WAITS = 1e-3  # s


def kind(it, i, j):
    return "".join(sorted((it.names[i], it.names[j])))


def bonds(it, among):
    """The bonds that at least one of these atoms has."""
    return {
        (min(i, j), max(i, j))
        for i in among
        for j in range(len(it.names))
        if i != j and np.linalg.norm(it.x[i] - it.x[j]) < BOND[kind(it, i, j)]
    }


def curvature(it, h=0.01):
    """The Hessian over the atoms that may move, eV/\u00c5\u00b2."""
    free = np.flatnonzero(~it.held)
    rest, rows = it.x.copy(), []
    for i in free:
        for axis in range(3):
            slopes = []
            for sign in (1, -1):
                it.x = rest.copy()
                it.x[i, axis] += sign * h
                slopes.append(it.energy()[1][free].ravel())
            rows.append((slopes[0] - slopes[1]) / (2 * h))
    it.x = rest
    return (np.array(rows) + np.array(rows).T) / 2


def vibrations(it, hessian):
    """The quanta of the vibrations, eV, the unstable ones negative."""
    weight = np.repeat([MASS[it.names[i]] ** -0.5 for i in np.flatnonzero(~it.held)], 3)
    square = np.linalg.eigvalsh(hessian * np.outer(weight, weight))
    return np.sign(square) * QUANTUM * np.sqrt(np.abs(square))


def shaking(quanta, warmth):
    """The free energy of vibrations, eV. Very soft ones count as 6 meV, since they are not springs."""
    q = np.maximum(quanta, 0.006)
    return float((q / 2 + warmth * np.log1p(-np.exp(-q / warmth))).sum())


def climb(it, steps=60, small=0.03, reach=0.12, along=None):
    """Goes uphill along the softest direction, or the one most like `along`, and downhill along all others, to a pass. Whether it has
    arrived."""
    free = np.flatnonzero(~it.held)
    hessian, follow = curvature(it), None if along is None else along[free].ravel()
    e, slope = it.energy()
    for _ in range(steps):
        g = slope[free].ravel()
        if np.abs(g).max() < small:
            return True
        values, modes = np.linalg.eigh(hessian)
        up = 0 if follow is None else int(np.argmax(np.abs(modes.T @ follow)))
        follow = modes[:, up]
        push = modes.T @ g
        shifted = np.maximum(np.abs(values), 0.5)
        move = -push / shifted
        move[up] *= -1
        step = modes @ move
        step *= min(1.0, reach / np.abs(step).max())
        it.x[free] += step.reshape(-1, 3)
        e, new = it.energy()
        gap = new[free].ravel() - g - hessian @ step
        # Bofill: a mixture of two updates, which may leave the Hessian with a direction that goes down.
        mix = (gap @ step) ** 2 / ((gap @ gap) * (step @ step) + 1e-30)
        powell = (np.outer(gap, step) + np.outer(step, gap)) / (step @ step) - (gap @ step) * np.outer(step, step) / (step @ step) ** 2
        hessian += mix * np.outer(gap, gap) / (gap @ step + 1e-30) + (1 - mix) * powell
        slope = new
    return False


def loaded(path, load, holder, cap):
    """The tool with what it carries. Hydrogens of acetylene come last."""
    names, x, held = tool_end(path)
    names = [holder if n == "Ge" else n for n in names]
    if cap:
        for k in (2, 3):
            around = [j for j in range(len(names)) if j != k and names[j] == "C" and np.linalg.norm(x[j] - x[k]) < 2.4]
            open_side = -sum((x[j] - x[k]) / np.linalg.norm(x[j] - x[k]) for j in around)
            x = np.vstack([x, x[k] + 1.53 * open_side / np.linalg.norm(open_side)])
        names, held = names + ["H", "H"], np.append(held, [False] * 2)
    if load == "acetylene":
        outward = np.array([[-0.55, 0, -0.93], [0.55, 0, -0.93]])
        names, x, held = names + ["H", "H"], np.vstack([x, x[:2] + outward]), np.append(held, [False] * 2)
    return Atoms(names, x, held, 0)


def moves(it, load):
    """Every bond to break and to form, as groups of atoms and the distances to go through."""
    n = len(it.names)
    ours = [0, 1] + ([n - 2, n - 1] if load == "acetylene" else [])
    there = bonds(it, ours + [2, 3])
    apart = lambda a, b: float(np.linalg.norm(it.x[a].mean(axis=0) - it.x[b].mean(axis=0)))
    way = lambda start, end: np.linspace(start, end, int(abs(end - start) / 0.12) + 2)[1:]
    yield "leaves as a whole", [0, 1], [2, 3], way(apart([0, 1], [2, 3]), apart([0, 1], [2, 3]) + 2.6)
    for i, j in sorted(b for b in there if set(b) & set(ours)):
        far = apart([i], [j])
        yield f"breaks {it.names[i]}{i}-{it.names[j]}{j}", [i], [j], way(far, far + 1.5)
    for i in ours:
        for j in range(n):
            far = apart([i], [j]) if j != i else 9.0
            if far < 3.7 and (min(i, j), max(i, j)) not in there and not (j in ours and j < i) and not it.held[j]:
                yield f"forms {it.names[i]}{i}-{it.names[j]}{j}", [i], [j], way(far, LENGTH[kind(it, i, j)])


def main():
    path, load, out = sys.argv[1:4]
    key = dict(word.split("=", 1) for word in sys.argv[4:])
    part, parts = (int(v) for v in key.get("part", "0/1").split("/"))
    open(out, "w").close()
    start = loaded(path, load, key.get("holder", "Ge"), "cap" in key)
    start.method.set("accuracy", 0.1)
    e0 = start.relax(small=0.01, steps=1500)
    start.write(out, "start")
    rest, near = start.x.copy(), range(4) if load == "pair" else [0, 1, 2, 3, len(start.names) - 2, len(start.names) - 1]
    before = bonds(start, near)
    still = vibrations(start, curvature(start))
    say(state="start", atoms=len(start.names), softest=[round(1000 * float(q), 1) for q in still[:3]], unit="meV")
    wanted = [m for m in moves(start, load) if m[0].startswith(key.get("only", ""))]
    for name, a, b, way in wanted[part::parts]:
        it = Atoms(start.names, rest, start.held, 0)
        it.method.set("accuracy", 0.1)
        top, at = -1.0, None
        for goal in way:
            e = it.relax(spring=(a, b, goal), small=0.06, steps=150) - e0
            if e > top:
                top, at = e, it.x.copy()
            if e > TOO_HIGH or e < top - 0.3:
                break
        found = dict(move=name, drawn_over=round(top, 2))
        if top > TOO_HIGH:
            say(**found, verdict="too high")
            continue
        end = it.relax(small=0.02, steps=600) - e0
        now = bonds(it, near)
        it.write(out, name)
        found |= dict(ends=round(end, 2), lost=sorted(before - now), new=sorted(now - before))
        if now == before:
            say(**found, verdict="comes back")
            continue
        it.x = at.copy()
        warm = {c: K * (c + 273.15) for c in (27, 75)}
        if name.startswith("leaves") and top - end < 0.05:
            rate = {c: kt / PLANCK * np.exp(-top / kt) for c, kt in warm.items()}
            found |= dict(hill=round(top, 2), verdict="climbs all the way")
        elif climb(it):
            hill, quanta = it.energy()[0] - e0, vibrations(it, curvature(it))
            it.write(out, f"pass: {name}")
            falls = quanta[0]
            free = {c: hill + shaking(quanta[1:], kt) - shaking(still, kt) for c, kt in warm.items()}
            rate = {c: kt / PLANCK * (1 + (falls / kt) ** 2 / 24) * np.exp(-free[c] / kt) for c, kt in warm.items()}
            found |= dict(hill=round(hill, 2), free=round(free[75], 2), ways_down=int((quanta < -0.003).sum()), verdict="pass")
        else:
            say(**found, verdict="no pass found: what it was drawn over is an upper limit")
            continue
        say(**found, per_second={c: f"{r:.1e}" for c, r in rate.items()}, in_a_millisecond={c: f"{-np.expm1(-r * WAITS):.1e}" for c, r in rate.items()})


if __name__ == "__main__":
    main()
