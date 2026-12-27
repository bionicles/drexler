#!/usr/bin/env python3
"""How whatever takes hydrogen off a tool gets rid of it again, in quantum chemistry (r2SCAN, def2-TZVP on def2-SVP shapes).

    uv run --python 3.11 --with pyscf==2.13.0 --with geometric empty_taker.py OUT.json

The taker is a carbon with a triple bond, here on a methyl group: CH3-CC. It holds a hydrogen more firmly than nearly anything
else does, so nothing can simply pull it off. But two germanium atoms with an open bond, here GeH3, can do it in turns:

1. One bonds to the carbon that has the hydrogen. That loosens the hydrogen.
2. The other takes the hydrogen. The triple bond comes back.
3. The first is pulled off, by force. The taker is empty.
4. Two germaniums with a hydrogen each give it off as H2, and are pulled apart, by force again.

Prints and writes the energy of every step, eV, and the way over the hill for the first two. Small molecules stand in for the ends
of real tools, there is no heat, and nothing here says how well tools can be aimed.
"""

import json
import sys

import numpy as np
from pyscf import dft, gto
from pyscf.geomopt.geometric_solver import optimize

HARTREE = 27.211386
ELECTRONS = {"H": 1, "C": 6, "Ge": 32}


def molecule(atoms, basis):
    unpaired = sum(ELECTRONS[symbol] for symbol, _ in atoms) % 2
    return gto.M(atom=atoms, basis=basis, spin=unpaired, verbose=0, max_memory=3000)


def method(shape):
    way = dft.UKS(shape, xc="r2scan").density_fit()
    way.grids.level = 3
    way.max_cycle = 150
    return way


def atoms_of(shape):
    return [(shape.atom_symbol(i), tuple(x)) for i, x in enumerate(shape.atom_coords(unit="Angstrom"))]


def relax(atoms, held=None):
    """The relaxed atoms and their energy. `held` keeps two atoms so far apart, Å: ((i, j), distance)."""
    options = {"maxsteps": 80}
    if held:
        (i, j), apart = held
        path = f"{sys.argv[1]}.held"
        open(path, "w").write(f"$set\ndistance {i + 1} {j + 1} {apart}\n")
        options["constraints"] = path
    shape = optimize(method(molecule(atoms, "def2-svp")), assert_convergence=False, **options)
    atoms = atoms_of(shape)
    fine = method(molecule(atoms, "def2-tzvp"))
    fine.kernel()
    assert fine.converged, "electrons did not settle"
    return atoms, float(fine.e_tot) * HARTREE


def ring(z, radius, turn=0.0):
    return [("H", (radius * np.cos(a + turn), radius * np.sin(a + turn), z)) for a in 2 * np.pi * np.arange(3) / 3]


def moved(atoms, by):
    return [(symbol, tuple(np.add(x, by))) for symbol, x in atoms]


C = lambda z: ("C", (0.0, 0.0, z))
METHYL = [C(-1.46), *ring(-1.85, 1.02)]
GERMYL = [("Ge", (0.0, 0.0, 0.0)), *ring(0.5, 1.45, 0.5)]
START = {
    "taker": [*METHYL, C(0), C(1.21)],
    "taker with hydrogen": [*METHYL, C(0), C(1.21), ("H", (0, 0, 2.28))],
    "germanium": GERMYL,
    "germanium with hydrogen": [*GERMYL, ("H", (0, 0, -1.53))],
    "germanium on taker": [*METHYL, C(0), C(1.21), *moved(GERMYL, (0, 0, 3.15))],
    "two germaniums": [*GERMYL, *[(s, (x, -y, -2.45 - z)) for s, (x, y, z) in GERMYL]],
    "hydrogen": [("H", (0, 0, 0)), ("H", (0, 0, 0.75))],
    # The hydrogen has bent away, and the germanium comes to the same carbon from the side.
    "loosened": [*METHYL, C(0), ("C", (0.0, 0.35, 1.27)), ("H", (0.0, 1.4, 1.5)), *moved([(s, (x, -z, y)) for s, (x, y, z) in GERMYL], (0.0, -1.1, 2.6))],
}

shapes, energy = {}, {}
for name, atoms in START.items():
    shapes[name], energy[name] = relax(atoms)
    print(name, round(energy[name], 3), flush=True)

steps = {
    "germanium bonds beside the hydrogen": (["taker with hydrogen", "germanium"], ["loosened"]),
    "another takes the hydrogen": (["loosened", "germanium"], ["germanium on taker", "germanium with hydrogen"]),
    "the first is pulled off": (["germanium on taker"], ["taker", "germanium"]),
    "two germaniums give off hydrogen": (["germanium with hydrogen"] * 2, ["two germaniums", "hydrogen"]),
    "and are pulled apart": (["two germaniums"], ["germanium"] * 2),
    "straight off, for comparison": (["taker with hydrogen", "germanium"], ["taker", "germanium with hydrogen"]),
}
total = lambda names: sum(energy[name] for name in names)
found = {"steps": {name: round(total(after) - total(before), 2) for name, (before, after) in steps.items()}}
print(json.dumps(found), flush=True)

# The hills. First, the germanium comes to the carbon that has the hydrogen.
found["comes"], atoms = [], shapes["loosened"]
for apart in (2.1, 2.3, 2.5, 2.7, 2.9, 3.2, 3.6):
    atoms, e = relax(atoms, ((5, 7), apart))
    found["comes"].append((apart, round(e - total(["taker with hydrogen", "germanium"]), 2)))
    print("comes", found["comes"][-1], flush=True)

# Then another one comes for the hydrogen: from its place on the carbon, outward.
loose = shapes["loosened"]
carbon, hydrogen = np.array(loose[5][1]), np.array(loose[6][1])
out = (hydrogen - carbon) / np.linalg.norm(hydrogen - carbon)
side = np.cross(out, [1.0, 0.0, 0.0])
side /= np.linalg.norm(side)
turned = lambda x: x[0] * np.cross(side, out) + x[1] * side + x[2] * out
found["takes"] = []
atoms = [*loose, *[(s, tuple(hydrogen + 2.9 * out + turned(x))) for s, x in GERMYL]]
for apart in (2.9, 2.6, 2.3, 2.1, 1.95, 1.8, 1.65):
    atoms, e = relax(atoms, ((6, 11), apart))
    found["takes"].append((apart, round(e - total(["loosened", "germanium"]), 2)))
    print("takes", found["takes"][-1], flush=True)
json.dump(found, open(sys.argv[1], "w"), indent=1)
