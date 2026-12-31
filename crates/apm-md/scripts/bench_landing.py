"""Writes what the page's bench shows about a pair of carbon atoms that a tool puts on diamond: web/assets/bench/landing.json.

    python3 bench_landing.py

The way down is in ../data/laying.xyz, and how the tool is pulled off in the last pictures of ../data/landing.xyz, both with energies by
r2SCAN. Hydrogens that only stand for more diamond are left out.
"""

import math

from pictures import pictures, places, publish

ENDS = {*range(16, 21), 22, *range(67, 81)}
PAIR = 28, 29
DIAMOND = 28  # atoms before the pair
BONDED = 1.75  # Å

seen = [(energies["r2scan"], atoms) for _, _, energies, atoms in pictures("laying")]
down = len(seen)
turn = next(energies["r2scan"] for _, moved, energies, _ in pictures("landing") if moved == "1.20")
seen += [(seen[down - 1][0] + energies["r2scan"] - turn, atoms) for _, moved, energies, atoms in pictures("landing") if float(moved) > 1.2]
kept = [i for i in range(len(seen[0][1])) if i not in ENDS]
bonds = [sum(math.dist(atoms[i][1], atoms[j][1]) < BONDED for i in PAIR for j in range(DIAMOND)) for _, atoms in seen]
publish(
    "landing",
    dict(
        atoms=[seen[0][1][i][0] for i in kept],
        pair=[kept.index(i) for i in PAIR],
        down=down,
        bonds=bonds,
        energy=[round(energy, 3) for energy, _ in seen],
        places=[places(atoms, kept) for _, atoms in seen],
    ),
)
print(len(seen), "pictures of", len(kept), "atoms:", *(f"{count} bonds {energy:+.2f} eV," for count, (energy, _) in zip(bonds, seen)))
