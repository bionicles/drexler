"""Writes what the page's bench shows about hydrogen that goes over to a crystal of germanium: web/assets/bench/leaving.json.

    python3 bench_germanium.py

The pictures and their energies (r2SCAN) are in ../data/onto_germanium.xyz. Each hydrogen has pictures of its own, the first of them
far away. Ends of the crystal that only stand for more germanium are left out.
"""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CRYSTAL = 9  # atoms of germanium, and after them the hydrogens that stand for more of it
ENDS = range(9, 21)
GOES = 25  # the hydrogen that goes over


def pictures():
    lines = (ROOT / "crates/apm-md/data/onto_germanium.xyz").read_text().splitlines()
    while lines:
        atoms = int(lines[0])
        which, _, *energies = lines[1].split()
        rows = [line.split() for line in lines[2 : atoms + 2]]
        yield which, dict(entry.split("=") for entry in energies), [(row[0], [float(v) for v in row[1:]]) for row in rows]
        lines = lines[atoms + 2 :]


def hop(which, goal):
    """The way of one hydrogen to the atom of the pair with this number."""
    seen = [(energies, atoms) for name, energies, atoms in pictures() if name == which]
    known = [(float(energies["r2scan"]), atoms) for energies, atoms in seen if "r2scan" in energies]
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
        places=[[round(value, 2) for i in kept for value in atoms[i][1]] for _, atoms in known],
    )


hops = [hop("first", 0), hop("second", 1)]
(ROOT / "web/assets/bench/leaving.json").write_text(json.dumps(hops, separators=(",", ":")) + "\n")
for one in hops:
    print(len(one["places"]), "pictures:", *(f"{apart} Å {energy:+.2f} eV," for apart, energy in zip(one["apart"], one["energy"])))
