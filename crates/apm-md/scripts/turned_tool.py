#!/usr/bin/env python3
"""The tool as it stands on its drum, and what it carries, all as calculated in ../data/two_rounds.xyz.

    uv run --python 3.11 --with numpy turned_tool.py > ../data/turned_tool.txt

Its end, 37 atoms, is the same as that of ../data/ridge_tool.txt, but turned about the vertical, so the diamond that holds it there is turned
along. Every line has an element, a part and a place, Å: x along the row that is laid, z up, from the middle of the pair just before it is
laid. The parts are `pair`, `end`, `cut` for hydrogens that stand in for the rest, and the `rest`. Then follows what it carries
earlier, seen from the same place: `whole` acetylene, and what is `left` after the first taker.
"""

import sys
from itertools import count

import numpy as np

from pictures import ROOT, pictures
from two_rounds import fit

TOOL = range(37)
PAIR, HYDROGEN = (37, 38), (39, 40)

lines = (ROOT / "crates/apm-md/data/ridge_tool.txt").read_text().splitlines()
old = [(name, part, np.array([float(v) for v in place])) for name, part, *place in (line.split() for line in lines if not line.startswith("#"))]

seen = {}
for title, _, _, atoms in pictures("two_rounds"):
    # Each atom has a number of its own, in the last column.
    seen[title] = {int(place[3]): (name, np.array(place[:3])) for name, place in atoms}
before = next(title for title in seen if title.startswith("1-landing"))
laying = seen[before]
middle = np.mean([laying[i][1] for i in PAIR], axis=0)
names = [laying[i][0] for i in TOOL]
tool = np.array([laying[i][1] for i in TOOL]) - middle

# Which atom is which: start from the two atoms of germanium and what is above them, either way round, and let the nearest ones find each other.
# What counts is how the upper part lies: it is held, and the diamond goes on there. The germanium moves with what it carries.
end = [(name, part, place) for name, part, place in old if part in ("end", "cut")]
was = np.array([place for *_, place in end])
upper = was[:, 2] > np.mean([place[2] for name, _, place in end if name == "Ge"]) + 2
centre = lambda x, of: x[[i for i, name in enumerate(of) if name == "Ge"]]
best = None
for flip in (1, -1):
    a, b = centre(was, [name for name, *_ in end]), centre(tool, names)[::flip]
    guide = lambda x, ge: np.vstack([ge, ge.mean(0) + [0, 0, 5]])
    lies = fit(guide(was, a), guide(tool, b))
    for _ in count():
        far = np.linalg.norm(lies(was)[:, None] - tool[None], axis=-1)
        far[np.array([[name != other for other in names] for name, *_ in end])] = 99
        mate = far.argmin(1)
        new = fit(was[upper], tool[mate[upper]])
        if np.allclose(new(was), lies(was)):
            break
        lies = new
    off = np.linalg.norm(lies(was) - tool[mate], axis=1)
    if best is None or off[upper].max() < best[0][upper].max():
        best = off, lies, mate
off, lies, mate = best
said = f"{off[upper].max():.2f} Å above, and {off.max():.2f} Å at the germanium"
assert len(set(mate)) == len(end) and off[upper].max() < 0.25 and off.max() < 0.8, f"they do not match: {said}"
print(f"the ends match to within {said}", file=sys.stderr)
part_of = {int(i): part for i, (_, part, _) in zip(mate, end)}

print("# element, part, x, y, z (Å); made by scripts/turned_tool.py")
put = lambda name, part, place: print(name, part, *(f"{v:.3f}" for v in place))
for i in PAIR:
    put("C", "pair", laying[i][1] - middle)
for i in TOOL:
    put(names[i], part_of[i], tool[i])
for name, part, place in old:
    if part == "rest":
        put(name, part, lies(place[None])[0])
for part, title in (("whole", "1-loaded"), ("left", "1-taker-1-gone")):
    there = seen[title]
    carries = fit(np.array([there[i][1] for i in TOOL]), tool)
    for i in (*PAIR, *HYDROGEN):
        if i in there:
            put(there[i][0], part, carries(there[i][1][None])[0])
