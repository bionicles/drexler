"""Writes what the page's bench shows about a pair of carbon atoms that a tool puts on diamond: web/assets/bench/landing.json.

    python3 bench_landing.py

The pictures and their energies (r2SCAN) are in ../data/landing.xyz. Hydrogens that only stand for more diamond are left out.
"""

from pictures import pictures, places, publish

ENDS = {*range(16, 21), 22, *range(67, 81)}
PAIR = 28, 29
DIAMOND = 28  # atoms before the pair

seen = [(float(number), energies["r2scan"], atoms) for _, number, energies, atoms in pictures("landing")]
kept = [i for i in range(len(seen[0][2])) if i not in ENDS]
publish(
    "landing",
    dict(
        atoms=[seen[0][2][i][0] for i in kept],
        pair=[kept.index(i) for i in PAIR],
        moved=[moved for moved, _, _ in seen],
        energy=[energy for _, energy, _ in seen],
        places=[places(atoms, kept) for _, _, atoms in seen],
    ),
)
print(len(seen), "pictures of", len(kept), "atoms:", *(f"{moved} Å {energy:+.2f} eV," for moved, energy, _ in seen))
