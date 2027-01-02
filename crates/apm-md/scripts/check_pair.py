#!/usr/bin/env python3
"""Asks density functional theory which of several structures of the same atoms lies lower (r2SCAN, def2-SVP).

    uv run --python 3.11 --with gpu4pyscf-cuda12x==1.7.0 --with pyscf==2.13.0 --with cupy-cuda12x==13.6.0 \\
        check_pair.py NAME=FILE.xyz:FRAME...

The files come from `lay_pair.py`; frame 0 is the start and -1 the end. Bare diamond has many loose bonds whose electrons
could pair up in many ways. They share the states in question, as if the electrons were at 1,600 K, which is what the
faster method does too. Prints energies in eV, measured from the first structure. The atoms stay where the faster method
has put them. With -v, prints every cycle.

With --open=N,M, atoms N and M begin with an open bond each, with opposite spins, as when two tools have not met yet. Then no
electrons are shared out, and the result has to settle a thousand times more exactly. Without it, such a state may fail to settle:
look at what is printed after the energy.

With --by=NAME, another functional is used, such as pbe0, which is better at the hills between states, but slower.

With --cpu, it leaves the graphics card alone, and only needs pyscf. That is for up to 80 atoms: it keeps large files on disk.
"""

import json
import sys
import time

from pyscf import gto
from units import HARTREE

if "--cpu" in sys.argv:
    from pyscf import dft
else:
    from gpu4pyscf import dft

FUNCTIONAL = next((word[len("--by=") :] for word in sys.argv if word.startswith("--by=")), "r2scan")
ELECTRONS = {"H": 1, "C": 6, "Si": 14, "Ge": 32}


def frame(path, number):
    lines = open(path).read().splitlines()
    atoms = int(lines[0])
    start = (number % (len(lines) // (atoms + 2))) * (atoms + 2) + 2
    return [(s, tuple(map(float, xyz))) for s, *xyz in (line.split() for line in lines[start : start + atoms])]


def pyscf_smearing(method):
    from pyscf.scf.addons import smearing

    return smearing(method, sigma=0.005, method="fermi")


def opposite(method, molecule, up, down):
    """A first guess in which the open bonds of two atoms, or groups of them, have opposite spins."""
    guess = method.get_init_guess(key="minao")
    for atom, sign in [(up, 1), (down, -1)]:
        first, last = molecule.aoslice_by_atom()[atom, 2:]
        part = guess[0, first:last, first:last] / ELECTRONS[molecule.atom_symbol(atom)]
        guess[0, first:last, first:last] += sign * part
        guess[1, first:last, first:last] -= sign * part
    return guess


def energy(atoms, apart=None):
    unpaired = sum(ELECTRONS[symbol] for symbol, _ in atoms) % 2
    molecule = gto.M(atom=atoms, basis="def2-svp", spin=unpaired, verbose=4 if "-v" in sys.argv else 0)
    # With density fitting, its integrals would fill the main memory, unless there are few atoms.
    if "--cpu" in sys.argv:
        assert len(atoms) <= 80, "too many atoms for the processor"
        molecule.max_memory = 3500
        method = dft.UKS(molecule, xc=FUNCTIONAL).density_fit()
        if not apart:
            method = pyscf_smearing(method)
    else:
        method = dft.UKS(molecule, xc=FUNCTIONAL).smearing(sigma=0.005, method="fermi")
    method.grids.level = 2
    # A few hundredths of an electronvolt are good enough: what is compared differs by several.
    method.conv_tol, method.conv_tol_grad, method.max_cycle = 5e-4, 0.2, 80
    if apart:
        method.conv_tol, method.conv_tol_grad, method.max_cycle, method.level_shift = 5e-7, 5e-4, 150, 0.1
        method.kernel(dm0=opposite(method, molecule, *apart))
    else:
        method.kernel()
    return float(method.e_tot) * HARTREE, bool(method.converged)


zero = None
open_bonds = next((word[len("--open=") :] for word in sys.argv if word.startswith("--open=")), "")
apart = [int(atom) for atom in open_bonds.split(",")] if open_bonds else None
for word in (word for word in sys.argv[1:] if "=" in word and not word.startswith("--")):
    name, place = word.split("=")
    path, number = place.rsplit(":", 1)
    atoms = frame(path, int(number))
    begin = time.time()
    value, is_settled = energy(atoms, apart)
    zero = value if zero is None else zero
    result = {"name": name, "ev": round(value - zero, 2), "total": round(value, 3), "settled": is_settled, "seconds": round(time.time() - begin)}
    print(json.dumps(result), flush=True)
