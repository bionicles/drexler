#!/usr/bin/env python3
"""Which trials of `lay_pair.py` went well: both carbons in their places, and no bond of the diamond below lost.

    uv run --python 3.11 --with numpy audit_trials.py FOLDER [part of a name]

A height gauge would pass a pair that sits right above torn bonds, and so would a look at the pair alone. So every bond of the
ground is compared between the first frame and the last. A run that goes on from an earlier one, NAME_on, is compared with where
that one began.
"""

import re
import sys
from pathlib import Path

import numpy as np

REACH = {"CC": 1.95, "CH": 1.35, "HH": 0.95, "CGe": 2.45, "GeGe": 2.8, "GeH": 1.8, "CSi": 2.3, "HSi": 1.75, "SiSi": 2.7}
# Bonds longer than this at the start were under strain already, and do not count as lost.
SOUND = 1.68
SEATED = 1.75
HELD = 2.6


def frames(path):
    """The first and the last one: names and places of the atoms."""
    lines = path.read_text().splitlines()
    size = int(lines[0]) + 2
    for start in (0, (len(lines) // size - 1) * size):
        rows = [line.split() for line in lines[start + 2 : start + size]]
        yield [r[0] for r in rows], np.array([[float(v) for v in r[1:4]] for r in rows])


def bonds(names, x):
    far = np.linalg.norm(x[:, None] - x[None], axis=2)
    pairs = zip(*np.nonzero(np.triu(far < max(REACH.values()), 1)))
    return {(int(i), int(j)): far[i, j] for i, j in pairs if far[i, j] < REACH.get("".join(sorted((names[i], names[j]))), 0.0)}


def places(path):
    """Where the pair belongs, as the log of the run says."""
    for log in (path.with_suffix(".txt"), path.with_name(re.sub("_on$", "", path.stem) + ".txt")):
        found = re.search(r"belongs on \[(\d+), (\d+)\]", log.read_text()) if log.exists() else None
        if found:
            return [int(found[1]), int(found[2])]


def judge(path):
    """Whether both carbons sit in their places and still hold each other, whether the tool has let go, and the bonds that the
    ground lost."""
    where = places(path)
    if not where:
        return None
    (names, before), (_, after) = frames(path)
    earlier = path.with_name(re.sub("_on$", "", path.stem) + ".xyz")
    if earlier != path and earlier.exists():
        first, start = next(frames(earlier))
        if first[: len(names)] == names:
            before = start[: len(names)]
    holders = [i for i, name in enumerate(names) if name in ("Ge", "Si")]
    # The pair comes right before what holds it. If it is whole acetylene, its two hydrogens stand between them.
    pair = [i for i, name in enumerate(names[: min(holders, default=len(names))]) if name == "C"][-2:]
    ground = pair[0]
    far = np.linalg.norm(after[pair][:, None] - after[where][None], axis=2)
    seated = min(max(far[0, 0], far[1, 1]), max(far[0, 1], far[1, 0])) < SEATED
    # A pair that has come apart is no pair, even if each half has found a place.
    seated &= np.linalg.norm(after[pair[0]] - after[pair[1]]) < SOUND
    free = not holders or np.linalg.norm(after[pair][:, None] - after[holders][None], axis=2).min() > HELD
    kept = bonds(names, after)
    # A neighbour that was laid before may hold on to the place from above while it is free, and has to let go of it then: that is
    # no harm. What holds the place from below or beside it is the diamond itself.
    above = lambda i, j: before[j][2] > before[i][2] + 0.6
    let_go = lambda i, j: (i in where and above(i, j)) or (j in where and above(j, i))
    lost = [
        k for k, length in bonds(names, before).items() if k[1] < ground and length < SOUND and k not in kept and not let_go(*k)
    ]
    return seated, free, [f"{names[i]}{i}-{names[j]}{j}" for i, j in lost]


def main():
    folder, part = Path(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else ""
    paths = [p for p in sorted(folder.glob("*.xyz")) if part in p.stem and ".film" not in p.name]
    judged = {p.stem: verdict for p in paths if (verdict := judge(p))}
    for name, (seated, free, lost) in judged.items():
        word = "beside" if not seated else "HARMED" if lost else "right"
        print(f"{word:7}{name}{'' if free else ' (on the tool)'}{': lost ' + ', '.join(lost) if lost else ''}")
    seated = [(free, lost) for is_seated, free, lost in judged.values() if is_seated]
    right = [free for free, lost in seated if not lost]
    print(f"{len(judged)} trials, {len(seated)} with the pair in its place, {len(right)} of these without harm,", end=" ")
    print(f"and {sum(right)} of those with the tool gone")


if __name__ == "__main__":
    main()
