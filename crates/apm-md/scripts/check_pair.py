#!/usr/bin/env python3
"""Asks density functional theory which of several structures of the same atoms lies lower (r2SCAN, def2-SVP).

    uv run --python 3.11 --with gpu4pyscf-cuda12x==1.7.0 --with pyscf==2.13.0 --with cupy-cuda12x==13.6.0 \\
        check_pair.py NAME=FILE.xyz:FRAME...

The files come from `lay_pair.py`; frame 0 is the start and -1 the end. Bare diamond has many loose bonds whose electrons
could pair up in many ways. They share the states in question, as if the electrons were at 1,600 K, which is what the
faster method does too. Prints energies in eV, measured from the first structure. The atoms stay where the faster method
has put them. With -v, prints every cycle.
"""

import json
import sys
import time

from gpu4pyscf import dft
from pyscf import gto

HARTREE = 27.211386
ELECTRONS = {"H": 1, "C": 6, "Ge": 32}


def frame(path, number):
    lines = open(path).read().splitlines()
    atoms = int(lines[0])
    start = (number % (len(lines) // (atoms + 2))) * (atoms + 2) + 2
    return [(s, tuple(map(float, xyz))) for s, *xyz in (line.split() for line in lines[start : start + atoms])]


def energy(atoms):
    unpaired = sum(ELECTRONS[symbol] for symbol, _ in atoms) % 2
    molecule = gto.M(atom=atoms, basis="def2-svp", spin=unpaired, verbose=4 if "-v" in sys.argv else 0)
    method = dft.UKS(molecule, xc="r2scan").smearing(sigma=0.005, method="fermi")
    # With density fitting, its integrals would fill the main memory.
    method.grids.level = 2
    # A few hundredths of an electronvolt are good enough: what is compared differs by several.
    method.conv_tol, method.conv_tol_grad, method.max_cycle = 5e-4, 0.2, 80
    method.kernel()
    return float(method.e_tot) * HARTREE, bool(method.converged)


zero = None
for word in (word for word in sys.argv[1:] if "=" in word):
    name, place = word.split("=")
    path, number = place.rsplit(":", 1)
    atoms = frame(path, int(number))
    begin = time.time()
    value, is_settled = energy(atoms)
    zero = value if zero is None else zero
    result = {"name": name, "ev": round(value - zero, 2), "settled": is_settled, "seconds": round(time.time() - begin)}
    print(json.dumps(result), flush=True)
