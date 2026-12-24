#!/usr/bin/env python3
"""The bond by which a tool holds acetylene: X-CH=CH2 with X = CH3 or GeH3, pulled apart.

    uv run --with pyscf --with geometric germanium_vinyl.py C|Ge

M06-2X/def2-SVP, everything but the bond relaxed at each length. Prints length, stiffness, energy
and breaking force. The ratios between Ge and C give the stand-in for germanium in the potential.
"""

import json
import pathlib
import sys
import tempfile

import numpy as np
from pyscf import dft, gto
from pyscf.geomopt import geometric_solver

HARTREE, NANONEWTON = 27.211386, 1.602177
element = sys.argv[1]
length, arm = {"C": (1.50, 1.09), "Ge": (1.94, 1.54)}[element]


def field(mol, spin, guess=None):
    mf = dft.UKS(mol).density_fit()
    mf.xc, mf.conv_tol, mf.grids.level = "m062x", 1e-8, 3
    return mf


def molecule(atoms, spin):
    return gto.M(atom=atoms, basis="def2-svp", spin=spin, verbose=0)


vinyl = [("C", (0, 0, 0)), ("C", (1.15, 0, 0.68)), ("H", (-0.95, 0, 0.54)), ("H", (1.15, 0, 1.77)), ("H", (2.1, 0, 0.14))]


def head(r):
    atoms = [(element, (0, 0, -r))]
    for k in range(3):
        a = np.radians(120 * k)
        atoms.append(("H", (0.943 * arm * np.cos(a), 0.943 * arm * np.sin(a), -r - 0.333 * arm)))
    return atoms


def held(r):
    """Energy with the bond held at `r`, eV."""
    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
        f.write(f"$set\ndistance 1 6 {r}\n")
    mol = geometric_solver.optimize(field(molecule(vinyl + head(r), 0), 0), constraints=f.name, maxsteps=40)
    # Pulled far apart, the electrons may lose their pairing.
    mf = field(mol, 0)
    paired = mf.kernel()
    a, b = mf.make_rdm1()
    first = mol.aoslice_by_atom()[5][2]
    a[first:, first:] *= 1.2
    b[first:, first:] *= 0.8
    mixed = field(mol, 0)
    return min(paired, mixed.kernel(np.array([a, b]))) * HARTREE


near = [length - 0.05, length, length + 0.05]
curve = {round(r, 3): held(r) for r in near + [length + d for d in (0.2, 0.35, 0.5, 0.65, 0.8, 1.0)]}
e = [curve[round(r, 3)] for r in near]
stiffness = (e[0] - 2 * e[1] + e[2]) / 0.05**2
rest = length - (e[2] - e[0]) / 0.1 / stiffness
apart = []
for atoms in (vinyl, head(0)):
    mol = geometric_solver.optimize(field(molecule(atoms, 1), 1), maxsteps=60)
    apart.append(field(mol, 1).kernel() * HARTREE)
lengths = sorted(curve)
forces = [(curve[b] - curve[a]) / (b - a) * NANONEWTON for a, b in zip(lengths, lengths[1:])]
print("RESULT", json.dumps({
    "element": element,
    "length": round(rest, 3),
    "stiffness_n_per_m": round(stiffness * NANONEWTON * 10, 0),
    "energy_ev": round(sum(apart) - min(curve.values()), 3),
    "force_nn": round(max(forces), 2),
    "curve": {str(k): round(v - min(curve.values()), 3) for k, v in curve.items()},
}))
