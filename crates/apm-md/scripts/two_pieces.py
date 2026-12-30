#!/usr/bin/env python3
"""Accurate energies while two pieces with an open bond each come together, such as a tool and a taker (def2-SVP).

    uv run --python 3.11 --with pyscf --with "numpy<2.3" two_pieces.py FILE.xyz FIRST FUNCTIONAL FRAME... [gone=FRAME:FIRST]

Such a state is hard to find when all electrons start anywhere. So each piece is calculated by itself first, and the two results are
put together, with opposite spins, as the start for the whole. FIRST is how many atoms the first piece has; the rest are the
second. With `gone`, another picture in which a hydrogen has changed sides: there, the pieces are divided after so many atoms, and
have no open bonds. Prints energies in eV, measured from the two pieces of the first picture far apart; how much spin there is
(0: none, 1: an open bond on either side); and whether the result has settled.
"""

import json
import sys
import time

import numpy as np
from pyscf import dft, gto

HARTREE = 27.211386
ELECTRONS = {"H": 1, "C": 6, "Si": 14, "Ge": 32}


def picture(path, number):
    lines = open(path).read().splitlines()
    atoms = int(lines[0])
    start = (number % (len(lines) // (atoms + 2))) * (atoms + 2) + 2
    return [(line.split()[0], [float(v) for v in line.split()[1:4]]) for line in lines[start : start + atoms]]


def settle(atoms, functional, density=None, open_bonds=0):
    mol = gto.M(atom=atoms, basis="def2-svp", spin=open_bonds, verbose=0, max_memory=3500)
    field = dft.UKS(mol, xc=functional).density_fit()
    field.grids.level, field.conv_tol, field.max_cycle = 3, 1e-6, 120
    field.level_shift, field.damp, field.diis_space = 0.15, 0.2, 12
    field.kernel(density)
    if not field.converged:  # slower, but surer
        surer = field.newton()
        surer.max_cycle = 40
        surer.kernel(field.mo_coeff, field.mo_occ)
        field = surer
    return field


def spin(field):
    return round(float(field.spin_square()[0]), 2)


def together(first, second, flip):
    """The densities of both pieces side by side, the second with its spins the other way round."""
    (a, b), (c, d) = first.make_rdm1(), second.make_rdm1()[:: -1 if flip else 1]
    n, m = len(a), len(c)
    whole = np.zeros((2, n + m, n + m))
    whole[0][:n, :n], whole[1][:n, :n], whole[0][n:, n:], whole[1][n:, n:] = a, b, c, d
    return whole


def main():
    path, cut, functional = sys.argv[1], int(sys.argv[2]), sys.argv[3]
    zero = None
    for word in sys.argv[4:]:
        begin = time.time()
        frame, after, open_bonds = (word, cut, 1) if "=" not in word else (*word[5:].split(":"), 0)
        atoms, after = picture(path, int(frame)), int(after)
        pieces = [settle(part, functional, open_bonds=open_bonds) for part in (atoms[:after], atoms[after:])]
        whole = settle(atoms, functional, together(*pieces, flip=True))
        apart = sum(piece.e_tot for piece in pieces)
        zero = apart if zero is None else zero
        print(
            json.dumps(
                {
                    "frame": word,
                    "ev": round((whole.e_tot - zero) * HARTREE, 3),
                    "pieces": round((apart - zero) * HARTREE, 3),
                    "spin": [spin(pieces[0]), spin(pieces[1]), spin(whole)],
                    "settled": [bool(f.converged) for f in (*pieces, whole)],
                    "seconds": round(time.time() - begin),
                }
            ),
            flush=True,
        )


if __name__ == "__main__":
    main()
