#!/usr/bin/env python3
"""Does the learned force field know our reactions? Compares it with finished values of accurate methods, on the same pictures (eV).

    python learned.py serve &
    uv run --python 3.11 --with "numpy<2.3" check_learned.py [../data/known_steps.xyz]

The pictures are steps in which a hydrogen changes sides, some of them only up to near the top. Their shapes come from GFN2-xTB, their
energies from r2SCAN and PBE0 with def2-SVP. The network was trained on another method with a larger basis set, so not every difference
is its fault.
"""

import json
import sys
from itertools import groupby
from pathlib import Path

import numpy as np

from learned import Learned


def pictures(path):
    lines = Path(path).read_text().splitlines()
    while lines:
        atoms = int(lines[0])
        rows = [line.split() for line in lines[2 : atoms + 2]]
        yield json.loads(lines[1]), [r[0] for r in rows], np.array([r[1:4] for r in rows], dtype=float)
        lines = lines[atoms + 2 :]


known = sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent.parent / "data" / "known_steps.xyz"
for step, group in groupby(pictures(known), key=lambda picture: picture[0]["step"]):
    group = list(group)
    learned = [Learned(symbols, note["open_bonds"]).energy(x)[0] for note, symbols, x in group]
    learned = [value - learned[0] for value in learned]
    accurate = [note["r2scan"] for note, _, _ in group]
    print(f"\n{step}: apart by up to {max(abs(a - b) for a, b in zip(learned, accurate)):.2f} eV")
    print("  r2SCAN ", *(f"{value:6.2f}" for value in accurate))
    if "pbe0" in group[0][0]:
        print("  PBE0   ", *(f"{note['pbe0']:6.2f}" for note, _, _ in group))
    print("  learned", *(f"{value:6.2f}" for value in learned))
