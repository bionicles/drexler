#!/usr/bin/env python3
"""The whole tool that lays pairs: the end that `lay_pair.py` simulates, and the diamond that holds it.

    uv run --python 3.11 --with numpy ridge_tool.py ridge_tip.txt OUT.xyz > ../data/ridge_tool.txt

OUT.xyz is what `lay_pair.py` wrote; its first frame has the tool relaxed, high above the surface. Every line has an
element, a part and a place, Å: x along the pair's row, z up, from the middle of the pair. The parts are, in the order of the
simulation, `pair`, `end`, and `cut` for hydrogens that stand in for the rest of the tool there; then the `rest`.
"""

import sys

import numpy as np

CH, CC = 1.09, 1.5402
HIGH, WIDE, OPENS = 9.6, 2.4, 0.3  # height above the germanium, and radius of the cone there and how it grows, Å
WAIST, NARROWS = 6.0, 0.35  # from that height on it gets narrower again: seven of them have to fit around a drum

rows = [r.split() for r in open(sys.argv[1]).read().split("FRAME")[1].splitlines()[1:]]
caps = np.array([[float(v) for v in r[2:5]] for r in rows if r[0] == "H" and r[1] == "T"])
rows = [r for r in rows if r[0] == "C" and r[1] in "GT"]
tip = np.array([[float(v) for v in r[2:5]] for r in rows])
hold = [i for i, r in enumerate(rows) if r[1] == "G"]
mid = tip[hold].mean(axis=0)

lines = open(sys.argv[2]).read().splitlines()
count = int(lines[0])
frame = [line.split() for line in lines[2 : 2 + count]]
germanium = next(i for i, r in enumerate(frame) if r[0] == "Ge")
ours = [(r[0], np.array([float(v) for v in r[1:4]])) for r in frame[germanium - 2 :]]
origin = (ours[0][1] + ours[1][1]) / 2
ours = [(s, p - origin) for s, p in ours]
carbons = np.array([p for s, p in ours[2:] if s == "C"])


def turned(angle, places=tip):
    c, s = np.cos(angle), np.sin(angle)
    return (places - mid) @ np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]])


def fit(angle):
    """How the diamond lies on the simulated end: the highest atom of that did not move, and the others hardly did."""
    top = carbons[np.argsort(-carbons[:, 2])]
    places = turned(angle)
    off = lambda shift: [np.linalg.norm(places + shift - t, axis=1).min() for t in top]
    # Of the shifts that put some atom there, the one that also fits the rest best.
    shift = min((top[0] - start for start in places), key=lambda shift: sum(off(shift)))
    return off(shift), shift


angle = min(np.radians([35.2644, -35.2644]), key=lambda a: sum(fit(a)[0]))
off, shift = fit(angle)
print("the carbons of the end, from the highest down, are so far from their places in the diamond:", np.round(off, 2), file=sys.stderr)
assert off[0] < 0.01 and max(off) < 0.25
diamond, caps = turned(angle) + shift, turned(angle, caps) + shift
bonded = [[k for k in np.flatnonzero(np.linalg.norm(diamond - p, axis=1) < 1.85) if k != i] for i, p in enumerate(diamond)]
known = [np.linalg.norm(carbons - p, axis=1).min() < 0.6 or i in hold for i, p in enumerate(diamond)]
floor = diamond[hold][:, 2].mean()
axis = diamond[hold][:, :2].mean(axis=0)
up = diamond[:, 2] - floor
kept = np.array(known) | ((up < HIGH) & (up > 0.5) & (np.linalg.norm(diamond[:, :2] - axis, axis=1) < WIDE + OPENS * np.minimum(up, WAIST) - NARROWS * np.maximum(up - WAIST, 0)))
held_by = lambda: np.array([sum(kept[k] for k in b) for b in bonded])
while (loose := kept & ~np.array(known) & (held_by() < 2)).any():  # nothing may hang by one bond
    kept &= ~loose
# And no missing atom may touch two others: their hydrogens would share one place.
while (shared := ~kept & (held_by() > 1) & (up < HIGH) & (up > 0.5)).any():
    kept |= shared
rest = [i for i in range(len(diamond)) if kept[i] and not known[i]]

print("# element, part, x, y, z (Å); made by scripts/ridge_tool.py")
say = lambda s, part, p: print(s, part, *(f"{v:.3f}" for v in p))
for n, (s, p) in enumerate(ours):
    in_the_way = s == "H" and any(np.linalg.norm(diamond[i] - p) < 0.75 for i in rest)
    say(s, "pair" if n < 2 else "cut" if in_the_way else "end", p)
hydrogens = []
for i in rest:
    say("C", "rest", diamond[i])
    hydrogens += [cap for cap in caps if np.linalg.norm(cap - diamond[i]) < 1.3 and cap[2] - floor < HIGH]
    for k in bonded[i]:
        # At the top, it goes on into the socket.
        if not kept[k] and up[k] < HIGH:
            away = diamond[k] - diamond[i]
            hydrogens.append(diamond[i] + away / np.linalg.norm(away) * CH)
for p in hydrogens:
    say("H", "rest", p)
print(len(ours), "simulated,", len(rest), "carbons and", len(hydrogens), "hydrogens more; top", round(float(diamond[rest][:, 2].max()), 2), file=sys.stderr)
shown = [p for s, p in ours if s == "H" and not any(np.linalg.norm(diamond[i] - p) < 0.75 for i in rest)] + hydrogens
whole = [(s, p) for (s, p) in ours if s != "H"] + [("C", diamond[i]) for i in rest] + [("H", p) for p in shown]
for s, p in whole[2:]:
    bonds = sum(0.1 < np.linalg.norm(p - q) < (1.3 if "H" in (s, t) else 2.2 if "Ge" in (s, t) else 1.85) for t, q in whole)
    assert s != "C" or bonds == 4 or p[2] - floor > HIGH - 1.6, f"a carbon with {bonds} bonds at {p}"
gaps = [np.linalg.norm(p - q) for n, p in enumerate(shown) for q in shown[n + 1 :]]
print("closest hydrogens", round(min(gaps), 2), "Å", file=sys.stderr)
assert min(gaps) > 1.6
