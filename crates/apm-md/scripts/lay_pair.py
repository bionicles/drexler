#!/usr/bin/env python3
"""A tool lays two carbons on C(110), in quantum molecular dynamics (GFN2-xTB).

    uv run --python 3.11 --with tblite --with "numpy<2.3" lay_pair.py ridge_tip.txt OUT.xyz key=value...

The surface is a cluster cut from diamond, with hydrogen on the cut bonds. The tip is a ridge of
diamond whose two holding atoms become germanium; it brings the pair without hydrogens. Or it is ready made, such as
`../data/cage_end.txt`. Keys:

    units, layers       size of the cluster
    cover=1             hydrogen on the face too, except in the places in use
    cover=groove        the same, but the whole groove in which the row grows has been cleared, not only two places
    whole=1             the tool brings whole acetylene, whose hydrogens then cap the row; so all that stands there has them too
    press=-d            the tool turns back so far, Å, before the place where it would lay its pair
    shield=n,n          hydrogen on these atoms of a face that is bare otherwise: the open neighbours of a gap, for instance
    shield=beside       those two that keep the diamond whole while a pair lands: in the row below, on the side away from the gap,
                        next to the place of the pair and to the one after it
    firm=1              hydrogens at the rim stay where they are, also those on the face: they stand for diamond that goes on, and
                        carbon would not hop to a neighbour as they can
    at=m, laid=m,m      the pair to lay, and those already there
    wall=1, wall=2      a finished row beside this one, or one on both sides; with -1, it is on the other side
    edge=n              the diamond ends n pairs after the one to lay: with 0, it is the last one of its row
    slant=1             with edge: the diamond ends at a wall (111), which stands upright on the face and cuts across the
                        rows. It cuts one bond in each row, always between two pairs
    cap=1               with slant: the outer carbon of the pair has kept its hydrogen, which belongs there in the end
    brink=1             the row to be built is the outermost one of its layer, and of the two rows below that it stands on,
                        the outer one is missing: it sticks out, like every second layer at the side of a block
    side=1              the same place, but the block ends a quarter of a lattice cell earlier. Then all outermost atoms
                        have something below them. Neighbours pair up along the row, as on C(001)-(2x1):H, and each has one
                        hydrogen. The tool brings such a pair as whole acetylene
    rim=1, rim=2        an ordinary pair near such a side: on top of its outermost atoms, or next to them in the same layer
    open=1              with rim=2: that side is not closed yet, as if ordinary rows came first
    tilt                how far the tool leans over the block, degrees
    md=1                run it: down, rest, up. Without it, only relax the start
    sink=step           instead: lower the tool by so many Å at a time without heat, and lift it again. Everything gives way
                        but the tool. Much quicker, and shows where a pair would slide to by itself
    lowest, clear, up   heights, Å: of the pair above its place at the lowest, and the way down and up
    speed, dwell        of the tool, Å/ps and ps
    press               how much further the tool goes down after it has rested, Å
    over                how far the tool pulls the pair sideways before it goes up, Å: towards the place of its second atom
    dx, dy, turn        misplacement of the tool, Å and degrees
    t, seed, dt, every  temperature, K; random numbers; time step, ps; steps between reports
    light=1             hydrogen as heavy as it is, which needs dt=0.0005; otherwise it weighs four times as much
    rub                 how fast heat is taken away, 1/ps. It is taken only from atoms further than `calm` Å from the
                        pair, if that is given; otherwise from all, also from those that react
    engine=learned      forces from a learned force field instead of GFN2-xTB, see `learned.py`; spin=n,n is then how many bonds
                        may be open in all, and the best number counts at each step. Not reliable on open faces
    te, spin            temperature of the electrons, K; with spin=n, their spins are treated, n of them unpaired
    film=n              also keep the atoms after every n steps, in OUT.film.xyz
    resume=1            with md: go on where this very run was interrupted, if it was. Its state is in OUT.state.npz
    load=OUT later=ps   go on from the end of an earlier run, without the tool
    from=OUT:n          go on from frame n of an earlier run, with the tool at its lowest
    after=n             with sink and from: that run was interrupted after n steps, so go on with the next one. Frame n is the one
    scan=1              with load: what it costs the loose end to bond, and to go to other open places instead
    step, strays        with scan: Å from one point of a way to the next, and how many other places to try
"""

import json
import sys
import time
from pathlib import Path

import numpy as np

HARTREE, BOHR = 27.211386, 0.529177
A = 3.567
STEP, RISE, BOND = A / 2**0.5, A / 8**0.5, A * 3**0.5 / 4
NUMBER = {"H": 1, "C": 6, "Si": 14, "Ge": 32}
HOLDERS = ("Ge", "Si")  # what can hold a pair in a tool
CAP = {"C": 1.09, "Ge": 1.54}
ACCEL = 9648.533  # Å/ps² for 1 eV/Å on 1 u

tip_file, out = sys.argv[1:3]
key = dict(a.split("=") for a in sys.argv[3:])
num = lambda k, d: float(key.get(k, d))
# Heavy hydrogens allow a longer step and leave what is favoured unchanged, but they are slower to change places.
MASS = {"H": 1.008 if num("light", 0) else 4.0, "C": 12.011, "Si": 28.086, "Ge": 72.63}


def lattice(reach):
    """Diamond with x along the rows [1-10], y along [001], z along [110]."""
    n = range(-reach, reach + 1)
    cell = np.array([[i, j, k] for i in n for j in n for k in n if (i + j + k) % 2 == 0]) * A / 2
    p = np.concatenate([cell, cell + A / 4])
    return np.stack([(p[:, 0] - p[:, 1]) / 2**0.5, p[:, 2], (p[:, 0] + p[:, 1]) / 2**0.5], axis=1)


def close(p, q, reach):
    return np.linalg.norm(p[:, None] - q[None], axis=2) < reach


sites = lattice(8)
layer = np.round(sites[:, 2] / RISE).astype(int)
# The row to be built is a zigzag in layer 1: its atoms stand by turns on one side of the groove between two rows below,
# and on the other.
chain = sites[(layer == 1) & (np.abs(sites[:, 1] - 3 * A / 8) < A / 6)]
chain = chain[np.argsort(chain[:, 0])]
assert np.allclose(np.linalg.norm(np.diff(chain, axis=0), axis=1), BOND), "neighbours in the row are bonded"
start = int(np.argmin(np.abs(chain[:, 0])))
side = "side" in key
# At a side, a pair takes every second atom of the row: those that stand on the row further in.
pair_sites = lambda m: chain[start + 4 * m : start + 4 * m + 3 : 2] if side else chain[start + 2 * m : start + 2 * m + 2]
centre = pair_sites(0).mean(axis=0)
walls = {0: [], 1: [A], 2: [A, -A], -1: [-A]}[int(num("wall", 0))]
brink = "brink" in key
rim = int(num("rim", 0))
# At a brink, no layer goes further out than the row to be built; at a side, no further than its outermost atoms are.
rows_out = lambda y: (y - centre[1]) / A
outer = 0.0 if side else {1: 0.375, 2: 0.875}.get(rim, np.inf)
limit = 0.2 if brink else outer + 0.05
beyond = rows_out(sites[:, 1]) > limit
is_outermost = lambda p: abs(rows_out(p[1]) - outer) < 0.02

units, layers = num("units", 4), int(num("layers", 3))
half = units * STEP / 2
# The surface is four rows wide, so that a finished row fits on both sides of the new one. Below, the cluster narrows along
# the facets (111), and it ends at (110): there, no two cut bonds point to the same missing atom, where two hydrogens
# would share one place.
inside = np.zeros(len(sites), bool)
if "slant" in key:
    cut = chain[start + 2] - chain[start + 1]
    beyond |= (sites - chain[start + 1] - 0.5 * cut - [num("edge", 0) * STEP, 0, 0]) @ cut > 0
for k in range(layers):
    y = np.abs(sites[:, 1] - centre[1])
    along = sites[:, 0] - centre[0]
    ends = half + STEP if "slant" in key else min(half, (num("edge", units) + 0.55) * STEP)
    inside |= (layer == -k) & (along > -half) & (along < ends) & (y < (1.70 - 0.5 * k) * A) & ~beyond
touching = lambda: close(sites, sites[inside], BOND + 0.1).sum(1) - inside
paired = np.array([is_outermost(p) for p in sites])  # these also have a bond to their neighbour
while (loose := inside & (touching() + paired < 2)).any():  # nothing may hang by one bond
    inside &= ~loose
shared = ~inside & (layer <= 0) & (touching() > 1) & ~((side or rim > 0) & beyond)
assert not shared.any(), f"{shared.sum()} missing atoms touch two others"
body = sites[inside]
atoms, x, role = ["C"] * len(body), list(body), ["held" if z < (1.5 - layers) * RISE else "free" for z in body[:, 2]]
bonds = close(body, body, BOND + 0.1).sum(1) - 1


def closed(p):
    """Where an outermost atom goes when it bonds to its neighbour in the row, and where its hydrogen is."""
    first = chain[start][0] if side else edge_row[np.argmin(abs(edge_row - centre[0]))]
    n = round((p[0] - first) / STEP)
    middle = first + (2 * (n // 2) + 0.5) * STEP
    way = np.sign(p[0] - middle)
    q = np.array([middle + 0.81 * way, p[1], p[2]])
    return q, q + [0.42 * way, 1.02, 0]


edge_row = np.unique(np.round([p[0] for p in body if is_outermost(p)], 3)) if side or rim else np.array([])
outermost = [i for i, p in enumerate(body) if is_outermost(p)]
if len(edge_row):
    even = lambda xs: len(xs) % 2 == 0
    for k in {round(body[i][2] / RISE) for i in outermost}:
        assert even([i for i in outermost if round(body[i][2] / RISE) == k]), "each of them has a neighbour to pair up with"

# What stands on the surface: pairs laid before, and finished rows, as far as there is diamond under them.
laid = [int(m) for m in key["laid"].split(",")] if key.get("laid") else []
shield = [int(n) for n in key["shield"].split(",")] if key.get("shield", "beside") != "beside" else []
within = sites[~beyond]
rows = [chain + [0, shift, 0] for shift in walls]
if "slant" in key:
    rows = [row[close(row, within, 0.1).any(1)] for row in rows]
rows = [row[close(row, body, BOND + 0.1).any(1)] for row in rows]
if rim == 2 and "open" not in key:  # the outermost atoms of the same layer
    there = sites[(layer == 1) & [is_outermost(p) for p in sites]]
    there = there[close(there, body, BOND + 0.1).any(1)]
    rows.append(there[np.argsort(there[:, 0])])
standing = np.concatenate([np.zeros((0, 3)), *map(pair_sites, laid), *rows])
taken = lambda q: len(standing) > 0 and close(standing, q[None], 0.1).any()
groove = np.concatenate([pair_sites(m) for m in range(-9, 10)]) if key.get("cover") == "groove" else np.zeros((0, 3))
cleared = lambda q: len(groove) > 0 and close(groove, q[None], 0.1).any()
# Hydrogen closes all bonds that were cut. On the surface, only a covered face has it, except under what stands there and
# under the pair to come.
goal = close(body, pair_sites(int(num("at", 0))), BOND + 0.1).any(1)
if key.get("shield") == "beside":
    low = min(np.flatnonzero(goal), key=lambda i: body[i][1])
    spots = [body[low] + [n * STEP / 2, -np.sqrt(BOND**2 - STEP**2 / 4), 0] for n in (1, 3)]
    shield = [int(np.argmin(np.linalg.norm(body - spot, axis=1))) for spot in spots]
    assert all(np.linalg.norm(body[i] - spot) < 0.1 for i, spot in zip(shield, spots)), "the piece of diamond ends there"
    print("hydrogen beside the gap on", shield)
for i, (p, n, is_goal) in enumerate(zip(body, bonds, goal)):
    if i in outermost:
        x[i], cap = closed(p)
        atoms.append("H"), x.append(cap), role.append(role[i])
        for q in sites[(~inside) & close(sites, p[None], BOND + 0.1)[:, 0]]:
            if q[2] < p[2] - 0.1:  # the lowest layer goes on below
                atoms.append("H"), x.append(x[i] + (q - p) * CAP["C"] / BOND), role.append("held")
        continue
    for q in sites[(~inside) & close(sites, p[None], BOND + 0.1)[:, 0]]:
        up = q[2] > p[2] + 0.1 and p[2] > -0.1
        if up and (taken(q) or is_goal or (n > 2 and cleared(q)) or (n > 2 and "cover" not in key and i not in shield)):
            continue
        atoms.append("H")
        x.append(p + (q - p) * CAP["C"] / BOND)
        role.append("free" if up and (n > 2 or "firm" not in key) else "held")
# An odd electron would sit somewhere on the face: close one place at the far rim.
if "cover" not in key and sum(NUMBER[a] for a in atoms) % 2:
    above = lambda p: next(q for q in sites[close(sites, p[None], BOND + 0.1)[:, 0]] if q[2] > p[2] + 0.1)
    face = [i for i, n in enumerate(bonds) if abs(body[i][2]) < 0.1 and n > 2 and not goal[i] and not taken(above(body[i]))]
    # Where all of the face is taken, on top of what stands there.
    open_ones = [body[i] for i in face] or list(standing)
    far = max(open_ones, key=lambda p: np.linalg.norm(p[:2] - centre[:2]))
    atoms.append("H"), x.append(far + (above(far) - far) * CAP["C"] / BOND), role.append("free")
for p in standing:
    if is_outermost(p):
        p, cap = closed(p)
        atoms.append("H"), x.append(cap), role.append("free")
    elif "whole" in key:
        above = next(q for q in sites[close(sites, p[None], BOND + 0.1)[:, 0]] if q[2] > p[2] + 0.1)
        atoms.append("H"), x.append(p + (above - p) * CAP["C"] / BOND), role.append("free")
    atoms.append("C"), x.append(p), role.append("free")
for row in rows[: len(walls)]:
    for end, inner in ((row[0], row[1]), (row[-1], row[-2])):
        away = (end - inner) * [1, -1, 0]
        atoms.append("H"), x.append(end + away * CAP["C"] / BOND), role.append("free")
surface = len(atoms)


def ready_made(text):
    """A tip as its file says: elements, `pair`, `free` or `tool` for atoms that are held, and places from the middle of the
    pair, which lies along x."""
    rows = [r.split() for r in text.splitlines() if not r.startswith("#")]
    return [(r[0], np.array([float(v) for v in r[2:5]]), "tool" if r[1] == "tool" else "free") for r in rows]


def from_ridge(text):
    """The end of a ridge, with a pair below it: the holding atoms, two shells of what is behind them, and hydrogen beyond."""
    rows = [r.split() for r in text.split("FRAME")[1].splitlines()[1:]]
    rows = [r for r in rows if r[1] in ("G", "T")]
    tip = np.array([[float(v) for v in r[2:5]] for r in rows])
    kind = [r[0] for r in rows]
    hold = [i for i, r in enumerate(rows) if r[1] == "G"]
    bonded = lambda i: [k for k in range(len(rows)) if k != i and np.linalg.norm(tip[k] - tip[i]) < (1.3 if "H" in (kind[i], kind[k]) else 1.85)]
    chosen = set(hold)
    for _ in range(int(num("shells", 2))):
        chosen |= {k for i in chosen for k in bonded(i) if kind[k] == "C"}
    while True:
        more = {k for i in chosen for k in bonded(i) if kind[k] == "C" and k not in chosen}
        more = {k for k in more if len([b for b in bonded(k) if b in chosen]) > 1}
        if not more:
            break
        chosen |= more
    above = lambda p: p - tip[hold].mean(axis=0) + [0, 0, 1.95]
    whole = [("C", np.array([way * 0.65, 0, 0]), "free") for way in (-1, 1)]
    if side or "whole" in key:
        whole += [("H", np.array([way * 1.2, 0, -0.93]), "free") for way in (-1, 1)]
    if "cap" in key:
        # It points to where the row would go on.
        whole.append(("H", np.array([1.01, -0.98, -0.25]), "free"))
    order = sorted(chosen, key=lambda i: (i not in hold, tip[i][0]))
    top = max(tip[i][2] for i in chosen)
    for i in order:
        whole.append(("Ge" if i in hold else "C", above(tip[i]), "free" if tip[i][2] < top - 0.6 else "tool"))
    for i in order:
        for k in bonded(i):
            if k in chosen or (i in hold and tip[k][2] < tip[i][2]):
                continue
            d = tip[k] - tip[i]
            place = above(tip[i] + d / np.linalg.norm(d) * CAP["Ge" if i in hold else "C"])
            whole.append(("H", place, "free" if kind[k] == "H" else "tool"))
    return whole


text = open(tip_file).read()
along = np.subtract(*pair_sites(int(num("at", 0)))[::-1])
angle = np.arctan2(along[1], along[0]) + np.radians(num("turn", 0.0))
spin = np.array([[np.cos(angle), -np.sin(angle), 0], [np.sin(angle), np.cos(angle), 0], [0, 0, 1]])
lean = np.radians(num("tilt", 0.0))
spin = np.array([[1, 0, 0], [0, np.cos(lean), -np.sin(lean)], [0, np.sin(lean), np.cos(lean)]]) @ spin
target = pair_sites(int(num("at", 0))).mean(axis=0) + [num("dx", 0), num("dy", 0), 0]
clear = num("clear", 3.0)
lowest = num("lowest", 0.6)
lift = target + [0, 0, lowest + clear]
pair = [surface, surface + 1]
brought = surface + (4 if side or "whole" in key else 3 if "cap" in key else 2)
germanium = []
for name, place, part in from_ridge(text) if "FRAME" in text else ready_made(text):
    if name in HOLDERS:
        germanium.append(len(atoms))
    atoms.append(name), x.append(lift + spin @ place), role.append(part)

x, role = np.array(x), np.array(role)
if "load" in key:  # what an earlier run left, without the tool
    lines = open(key["load"]).read().splitlines()[-len(atoms):]
    assert [line.split()[0] for line in lines] == atoms, "another surface"
    x = np.array([[float(v) for v in line.split()[1:]] for line in lines])[:brought]
    atoms, role, germanium = atoms[:brought], role[:brought], []
if "from" in key:
    path, frame = key["from"].rsplit(":", 1)
    lines = open(path).read().splitlines()[int(frame) * (len(atoms) + 2) + 2 :][: len(atoms)]
    assert [line.split()[0] for line in lines] == atoms, "another surface"
    x = np.array([[float(v) for v in line.split()[1:]] for line in lines])
numbers = np.array([NUMBER[a] for a in atoms])
mass = np.array([MASS[a] for a in atoms])[:, None]
odd = int(numbers.sum() % 2)
print(len(atoms), "atoms", {s: atoms.count(s) for s in ("H", "C", *HOLDERS) if s in atoms}, "tool", len(atoms) - surface, "odd" if odd else "even", flush=True)


if key.get("engine") == "learned":
    from learned import Learned

    method = Learned(atoms, [int(n) for n in key.get("spin", str(odd)).split(",")])
else:
    from tblite.interface import Calculator

    method = Calculator("GFN2-xTB", numbers, x / BOHR, uhf=int(num("spin", odd)))
    if "spin" in key:
        method.add("spin-polarization", 1.0)
    method.set("verbosity", 0)
    method.set("temperature", num("te", 1500) * 3.166808e-6)
    method.set("max-iter", 300)
    electrons = None


def energy(x):
    """Energy, eV, and slope, eV/Å; the electrons start from where they were."""
    global electrons
    if key.get("engine") == "learned":
        return method.energy(x)
    method.update(x / BOHR)
    try:
        r = method.singlepoint(electrons)
    except Exception:  # lost: start afresh
        r = method.singlepoint()
    electrons = r
    return float(r.get("energy")) * HARTREE, r.get("gradient") * HARTREE / BOHR


def relax(x, free, steps, small=0.08):
    v, dt, mix, good = np.zeros_like(x), 0.08, 0.1, 0
    for n in range(steps):
        e, slope = energy(x)
        f = np.where(free[:, None], -slope, 0.0)
        worst = np.linalg.norm(f, axis=1).max()
        if worst < small:
            break
        if (f * v).sum() > 0:
            v = (1 - mix) * v + mix * f * np.linalg.norm(v) / np.linalg.norm(f)
            good += 1
            if good > 4:
                dt, mix = min(1.15 * dt, 0.28), 0.99 * mix
        else:
            v, dt, mix, good = np.zeros_like(x), 0.5 * dt, 0.1, 0
        v = v + dt * f
        move = dt * v
        x = x + move * min(1.0, 0.12 / max(np.linalg.norm(move, axis=1).max(), 1e-9))
    return x, e, worst, n


def neighbours(x, i):
    d = np.linalg.norm(x - x[i], axis=1)
    reach = [1.3 if "H" in (a, atoms[i]) else 2.35 if a in HOLDERS or atoms[i] in HOLDERS else 1.8 for a in atoms]
    name = lambda k: atoms[k] if atoms[k] in HOLDERS else "pair" if k in pair else atoms[k] + ("s" if k < len(body) else "l" if k < surface else "t")
    return [f"{name(k)}{k}:{d[k]:.2f}" for k in np.argsort(d)[1:] if d[k] < reach[k]]


def keep_frame(path, tag, x):
    with open(path, "a") as file:
        print(len(atoms), f"\n{tag}", file=file)
        for s, q in zip(atoms, x):
            print(s, *np.round(q, 4), file=file)


def note(tag, x, **more):
    print(json.dumps({"at": tag, **more, "pair": [neighbours(x, p) for p in pair]}), flush=True)
    keep_frame(out, tag, x)


# At a brink, one end of the pair has nothing below it.
below = [np.flatnonzero(close(body, p[None], BOND + 0.1)[:, 0]) for p in pair_sites(int(num("at", 0)))]
assert sorted(map(len, below)) == ([0, 1] if brink and not side else [1, 1]), f"each end has a place of its own: {below}"
places = [int(b[0]) if len(b) else None for b in below]
print("the pair belongs on", places, flush=True)
begin = time.time()
state = Path(out + ".state.npz")
resuming = "resume" in key and state.exists()
if "from" not in key and not resuming:
    x, e, worst, n = relax(x, role == "free" if "sink" in key else role != "held", 250)
    note("relaxed", x, energy_ev=round(e, 3), worst=round(worst, 3), steps=n, seconds_per_step=round((time.time() - begin) / (n + 1), 3))
if "time" in key:
    rng = np.random.default_rng(1)
    begin = time.time()
    for _ in range(20):
        x = x + rng.normal(size=x.shape) * 0.004
        energy(x)
    print("seconds per step", round((time.time() - begin) / 20, 3))


def draw(x, i, j, goal, stiff=30.0):
    """Relaxes with atoms i and j drawn to a distance; the energy leaves out the spring."""
    global energy
    plain = energy

    def held(x):
        e, slope = plain(x)
        d = x[i] - x[j]
        far = np.linalg.norm(d)
        slope = slope.copy()
        slope[i] += stiff * (far - goal) * d / far
        slope[j] -= stiff * (far - goal) * d / far
        return e, slope

    energy = held
    try:
        x, _, worst, n = relax(x, role != "held", 120)
    finally:
        energy = plain
    return x, plain(x)[0], float(np.linalg.norm(x[i] - x[j])), worst


if "scan" in key:  # the ways open to the loose end, and what each costs
    ends = [min(np.linalg.norm(x[p] - x[k]) for k in range(len(body))) for p in pair]
    loose = pair[int(np.argmax(ends))]
    fixed_at = min(range(len(body)), key=lambda k: min(np.linalg.norm(x[p] - x[k]) for p in pair))
    place = [k for k in places if k != fixed_at][0]
    held_by = lambda k: sum(0.1 < np.linalg.norm(x[k] - q) < 1.75 for q in x)
    open_ones = [k for k in range(len(atoms)) if atoms[k] == "C" and k not in pair + places and role[k] == "free" and held_by(k) < 4]
    near = sorted(open_ones, key=lambda k: np.linalg.norm(x[k] - x[loose]))[: int(num("strays", 3))]
    zero = energy(x)[0]
    for name, other, end in [("close", place, 1.50)] + [(f"stray to {k}", k, 1.50) for k in near]:
        y, begin_at = x.copy(), float(np.linalg.norm(x[loose] - x[other]))
        way = []
        for goal in np.append(np.arange(begin_at, end, -num("step", 0.15)), end):
            y, e, d, worst = draw(y, loose, other, goal)
            way.append((round(d, 2), round(e - zero, 2)))
        print(json.dumps({"way": name, "from": round(begin_at, 2), "steps": way, "barrier_ev": max(e for _, e in way), "gain_ev": way[-1][1]}), flush=True)
    sys.exit()
if "sink" in key:
    step, done = num("sink", 0.15), int(num("after", 0))
    for tag, way, length in (("down", -1, clear + num("press", 0.0)), ("up", 1, num("up", 3.5))):
        steps = round(length / step)
        begin, done = min(done, steps), max(done - steps, 0)
        for n in range(begin + 1, steps + 1):
            x[role == "tool"] += [0, 0, way * step]
            x, e, worst, _ = relax(x, role == "free", 60, small=0.12)
            note(f"{tag} {n * step:.2f}", x, energy_ev=round(e, 2), worst=round(worst, 2))
if "md" not in key:
    sys.exit()

rng = np.random.default_rng(int(num("seed", 1)))
kt = num("t", 300) * 8.617333e-5
dt = num("dt", 0.0015)
free = (role == "free")[:, None]
v = np.where(free, rng.normal(size=x.shape) * np.sqrt(kt * ACCEL / mass), 0.0)
speed, dwell, high = num("speed", 2.0), num("dwell", 0.5), num("up", 3.5)
over = num("over", 0.0)
aside = np.sign(over) * speed * along / np.linalg.norm(along)
press = num("press", 0.0)
stages = [("down", (clear + min(press, 0.0)) / speed, [0, 0, -speed]), ("rest", dwell, [0, 0, 0])]
if press > 0:
    stages += [("press", press / speed, [0, 0, -speed]), ("pressed", dwell, [0, 0, 0])]
stages += [("over", abs(over) / speed, aside), ("up", high / speed, [0, 0, speed])]
if "from" in key:
    stages = stages[2:]
if "load" in key:
    stages = [("later", num("later", 5.0), [0, 0, 0])]
clock, saved = 0, 0
if resuming:
    kept = np.load(state)
    x, saved = kept["x"], int(kept["clock"])
    if "v" in kept:  # otherwise the atoms move anew, as warm as before
        v, rng.bit_generator.state = kept["v"], json.loads(str(kept["rng"]))
    print(f"goes on after {saved * dt:.1f} ps", flush=True)
_, slope = energy(x)


def save():
    """Keeps all that it takes to go on from here. An interruption while it writes leaves the last state as it was."""
    fresh = Path(out + ".fresh.npz")
    np.savez(fresh, x=x, v=v, clock=clock, rng=json.dumps(rng.bit_generator.state))
    fresh.replace(state)


def friction():
    """What each atom keeps of its speed in a step, and how hard it is jostled: not at all while it is close to the pair."""
    near = np.linalg.norm(x[:, None] - x[pair], axis=2).min(axis=1) < num("calm", -1)
    rub = np.where(near, 0.0, num("rub", 2.0))[:, None]
    return np.exp(-rub * dt), np.sqrt(1 - np.exp(-2 * rub * dt))


for tag, length, way in stages:
    for k in range(int(round(length / dt))):
        if clock < saved:
            clock += 1
            continue
        if clock % int(num("every", 50)) == 0:
            keep, noise = friction()
        v += np.where(free, -0.5 * dt * ACCEL * slope / mass, 0.0)
        x = x + 0.5 * dt * v
        v = np.where(free, keep * v + noise * rng.normal(size=x.shape) * np.sqrt(kt * ACCEL / mass), 0.0)
        x = x + 0.5 * dt * v
        x[role == "tool"] += np.multiply(way, dt)
        e, slope = energy(x)
        v += np.where(free, -0.5 * dt * ACCEL * slope / mass, 0.0)
        clock += 1
        if "film" in key and clock % int(key["film"]) == 0:
            keep_frame(out + ".film.xyz", tag, x)
        if clock % int(num("every", 50)) == 0:
            note(f"{tag} {clock * dt:.1f} ps", x, energy_ev=round(e, 2), **({"height": round(float(x[germanium][:, 2].mean() - target[2] - 1.95), 2)} if germanium else {}))
            save()
x, e, worst, n = relax(x, role == "free", 250)
note("end", x, energy_ev=round(e, 3), worst=round(worst, 3))
state.unlink(missing_ok=True)
