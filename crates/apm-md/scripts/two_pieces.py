#!/usr/bin/env python3
"""Accurate energies while two pieces with an open bond each come together, such as a tool and a taker (def2-SVP).

    uv run --python 3.11 --with pyscf --with "numpy<2.3" two_pieces.py FILE.xyz FIRST FUNCTIONAL FRAME... [gone=FRAME:FIRST]

Such a state is hard to find when all electrons start anywhere. So each piece is calculated by itself first, and the two results are
put together, with opposite spins, as the start for the whole. FIRST is how many atoms the first piece has; the rest are the
second. With `gone`, another picture in which a hydrogen has changed sides: there, the pieces are divided after so many atoms, and
have no open bonds. With WATCH=1 in the environment, each step is reported. Prints energies in eV, measured from the two pieces of the first picture far apart; how much spin there is
(0: none, 1: an open bond on either side); and whether the result has settled.
"""

import json
import os
import sys
import time

import numpy as np
from pyscf import dft, gto

HARTREE = 27.211386
ELECTRONS = {"H": 1, "C": 6, "Si": 14, "Ge": 32}


def potentials(atoms, basis):
    """What stands for the inner electrons of heavy atoms."""
    return {symbol: basis for symbol, _ in atoms if symbol not in ELECTRONS}


def picture(path, number):
    lines = open(path).read().splitlines()
    atoms = int(lines[0])
    start = (number % (len(lines) // (atoms + 2))) * (atoms + 2) + 2
    return [(line.split()[0], [float(v) for v in line.split()[1:4]]) for line in lines[start : start + atoms]]


SHARE = float(os.environ.get("SHARE", 0.16))  # of the graphics card's time, on average, that a calculation may take


def on_card(atoms, functional, density=None, open_bonds=0, basis="def2-svp"):
    """The same as `settle`, on the graphics card: only one calculation at a time, with a pause before the next, so that others keep their
    share. Set CUPY_GPU_MEMORY_LIMIT and CARD_LOCK in the environment. With the small basis, the electrons' repulsion is fitted, which
    is quicker; with a larger one, that would take too much memory. Returns the energy in hartree, whether it has settled, the spin,
    and the density."""
    import fcntl

    from gpu4pyscf import dft as card

    mol = gto.M(atom=atoms, basis=basis, ecp=potentials(atoms, basis), spin=open_bonds, verbose=0, max_memory=int(os.environ.get("MEGABYTES", 6000)))
    model = lambda: card.UKS(mol, xc=functional).density_fit() if basis == "def2-svp" else card.UKS(mol, xc=functional)
    with open(os.environ["CARD_LOCK"], "a+") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        lock.seek(0)
        time.sleep(max(0.0, float(lock.read() or 0) - time.time()))  # the pause that the last calculation has earned the others
        begin, work = time.time(), time.process_time()
        field = model()
        field.diis_space, field.max_cycle, field.level_shift, field.conv_check = 8, 60, 0.25, False
        for fineness, tolerance, damping, slope in ((0, 3e-5, 0.2, 5e-3), (1, 1e-6, 0.0, 1.5e-3)):
            field.grids = card.gen_grid.Grids(mol)
            field.grids.level, field.conv_tol, field.damp, field.conv_tol_grad = fineness, tolerance, damping, slope
            field.kernel(density)
            density = field.make_rdm1()
        plain = model()
        plain.grids.level = 3
        if basis == "def2-svp":
            plain.with_df = field.with_df
        energy = float(plain.energy_tot(density))
        found = energy, bool(field.converged), spin(field), density
        # When others are at work too, much of the time goes by waiting for them. The processor time of this program tells what it did
        # itself, as it drives the card all the while.
        worked = min(time.time() - begin, time.process_time() - work)
        lock.truncate(0)
        print(time.time() + worked * (1 / SHARE - 1), file=lock, flush=True)
    return found


def settle(atoms, functional, density=None, open_bonds=0):
    """Finds the state on a coarse grid first, held back so that it does not swing, then on a medium one. The energy comes from
    a fine grid, in a single step: it hardly depends on where the state was found, and each step there takes many times as long."""
    mol = gto.M(atom=atoms, basis="def2-svp", ecp=potentials(atoms, "def2-svp"), spin=open_bonds, verbose=0, max_memory=int(os.environ.get("MEGABYTES", 3500)))
    field = dft.UKS(mol, xc=functional).density_fit()
    field.diis_space, field.max_cycle, field.level_shift = 8, 25, 0.25
    field.conv_tol_grad = 4e-3  # as close as these grids allow: the energy is then right to a hundred-thousandth
    field.conv_check = False  # it looks once more without the shift, and takes that for a failure
    if "WATCH" in os.environ:
        field.callback = report
    for fineness, tolerance, damping in ((0, 3e-5, 0.2), (1, 1e-5, 0.0)):
        field.grids = dft.gen_grid.Grids(mol)
        field.grids.level, field.conv_tol, field.damp = fineness, tolerance, damping
        field.kernel(density)
        if not field.converged:  # It swings. This is slower, but surer.
            surer = field.newton()
            surer.max_cycle, surer.conv_tol_grad = 40, 4e-3
            surer.kernel(field.mo_coeff, field.mo_occ)
            field.mo_coeff, field.mo_occ, field.converged = surer.mo_coeff, surer.mo_occ, surer.converged
        density = field.make_rdm1()
    density = field.make_rdm1()
    plain = dft.UKS(mol, xc=functional).density_fit(with_df=field.with_df)
    plain.grids.level = 3
    field.e_tot = plain.energy_tot(density)
    return field


def report(now):
    """Says how far a calculation has come."""
    print(now.get("cycle", "surer"), round(float(now["e_tot"]), 6), round(float(now.get("norm_gorb", 0)), 5), file=sys.stderr, flush=True)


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
                    "total": round(whole.e_tot * HARTREE, 3),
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
