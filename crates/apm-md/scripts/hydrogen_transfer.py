#!/usr/bin/env python3
"""How high the barrier is when a hydrogen passes from one atom to a carbon with an open bond.

    uv run --with pyscf --with geometric hydrogen_transfer.py ge|c|ch4|ethynyl [threads]

Finds the saddle point of R· + H-X with M06-2X/def2-SVP and takes energies with M06-2X/def2-TZVP.
R is (CH3)3C, like a carbon in the surface of diamond. X is GeH3 (`ge`), C(CH3)3 (`c`) or, with CH3
as R, CH3 (`ch4`), whose barrier has been measured. Without corrections for zero-point motion.
"""

import json
import sys

import numpy as np
from pyscf import dft, gto, lib
from pyscf.geomopt import geometric_solver
from units import HARTREE

case = sys.argv[1]
lib.num_threads(int(sys.argv[2]) if len(sys.argv) > 2 else 4)


def methyl_like(center, up, turn, arms, length, tilt=0.30):
    """A center with three arms pointing away from its open bond, which points along `up` z."""
    atoms, along = [(center, np.zeros(3))], up
    for k in range(3):
        angle = np.radians(120 * k + turn)
        out = np.array([np.cos(angle), np.sin(angle), 0]) * np.sqrt(1 - tilt**2) - np.array([0, 0, tilt * along])
        atoms.append((arms, out * length))
        if arms == "C":
            side = np.array([-np.sin(angle), np.cos(angle), 0])
            third = np.cross(out, side)
            for h in range(3):
                around = np.radians(120 * h)
                atoms.append(("H", out * (length + 0.36) + 1.03 * (np.cos(around) * third + np.sin(around) * side)))
    return atoms


def shift(atoms, by):
    return [(e, x + np.array([0, 0, by])) for e, x in atoms]


RADICAL = {"ge": ("C", 1.52), "c": ("C", 1.52), "ch4": ("H", 1.09), "ethynyl": ("C", 1.52)}[case]
near, bond = {"ge": (1.75, 1.60), "c": (1.36, 1.36), "ch4": (1.34, 1.34), "ethynyl": (1.25, 1.6)}[case]
radical = methyl_like("C", 1, 0, *RADICAL)
if case == "ge":
    donor = methyl_like("Ge", -1, 60, "H", 1.54, 0.33)
elif case == "c":
    donor = methyl_like("C", -1, 60, "C", 1.52)
else:
    donor = methyl_like("C", -1, 60, "H", 1.09)
hydrogen = [("H", np.zeros(3))]


def field(atoms, spin, basis="def2-svp"):
    mf = dft.UKS(gto.M(atom=atoms, basis=basis, spin=spin, verbose=0)).density_fit()
    mf.xc, mf.conv_tol, mf.grids.level = "m062x", 1e-8, 3
    return mf


def energy(mol, spin):
    mf = field([(mol.atom_symbol(i), mol.atom_coord(i, unit="Ang")) for i in range(mol.natm)], spin, "def2-tzvp")
    return mf.kernel() * HARTREE


def least(atoms, spin):
    mol = geometric_solver.optimize(field(atoms, spin), maxsteps=80)
    return energy(mol, spin), mol


results = {}
results["radical"], _ = least(radical, 1)
results["donor"], donor_mol = least(donor + shift(hydrogen, -bond), 0)
results["donor_open"], _ = least(donor, 1)
results["radical_filled"], _ = least(radical + shift(hydrogen, 1.10), 0)
saddle = radical + shift(hydrogen, near) + shift(donor, near + bond)
mol = geometric_solver.optimize(field(saddle, 1), transition=True, maxsteps=120)
results["saddle"] = energy(mol, 1)
x = mol.atom_coords(unit="Ang")
h = len(radical)
start = results["radical"] + results["donor"]
print("RESULT", json.dumps({
    "case": case,
    "barrier_ev": round(results["saddle"] - start, 3),
    "reaction_ev": round(results["donor_open"] + results["radical_filled"] - start, 3),
    "carbon_to_hydrogen": round(float(np.linalg.norm(x[h] - x[0])), 3),
    "hydrogen_to_donor": round(float(np.linalg.norm(x[h + 1] - x[h])), 3),
}))
