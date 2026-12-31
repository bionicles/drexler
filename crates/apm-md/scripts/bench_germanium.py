"""Writes what the page's bench shows about hydrogen that goes over to a crystal of germanium: web/assets/bench/leaving.json.

    python3 bench_germanium.py

The pictures and their energies (r2SCAN) are in ../data/onto_germanium.xyz. Each hydrogen has pictures of its own, the first of them
far away. Ends of the crystal that only stand for more germanium are left out.
"""

import math

from pictures import pictures, places, publish

CRYSTAL = 9  # atoms of germanium, and after them the hydrogens that stand for more of it
ENDS = range(9, 21)
GOES = 25  # the hydrogen that goes over


def hop(which, goal):
    """The way of one hydrogen to the atom of the pair with this number."""
    known = [(energies["r2scan"], atoms) for way, _, energies, atoms in pictures("onto_germanium") if way == which and "r2scan" in energies]
    kept = [i for i in range(len(known[0][1])) if i not in ENDS]
    rests = math.dist(known[-1][1][GOES][1], known[-1][1][goal][1])
    apart = [math.dist(atoms[GOES][1], atoms[goal][1]) for _, atoms in known]
    assert apart == sorted(apart, reverse=True) and rests < 1.6, f"the {which} hydrogen does not come steadily closer: {apart}"
    return dict(
        atoms=[known[0][1][i][0] for i in kept],
        goes=kept.index(GOES),
        crystal=CRYSTAL,
        apart=[round(value, 2) for value in apart],
        energy=[energy for energy, _ in known],
        places=[places(atoms, kept) for _, atoms in known],
    )


hops = [hop("first", 0), hop("second", 1)]
publish("leaving", hops)
for one in hops:
    print(len(one["places"]), "pictures:", *(f"{apart} Å {energy:+.2f} eV," for apart, energy in zip(one["apart"], one["energy"])))
