#!/usr/bin/env python3
"""Gets a taker rid of the hydrogen that it has taken, so that it can be used again. Fast quantum mechanics.

    uv run --python 3.11 --with tblite --with "numpy<2.3" free_taker.py Ge|Si Ge|Si OUT.xyz [LEAN BACK]

The taker is a pair of carbon atoms with a triple bond, upright on a third one: see `both_at_once.py`. It holds on to a hydrogen
by some 5.7 eV, more than any other atom would give for it. So first, a helper with an open bond comes from the side and bonds to
the same carbon. That turns the triple bond into a double one, and the next carbon has an open bond: now the hydrogen sits
loosely. Then a second taker, with a weaker hold, takes it away. And last, the helper is pulled off, and the triple bond closes
again behind it. The first argument is the atom of the helper, and the second that of the other taker. The helper comes from LEAN
degrees below the horizontal. The chain of carbon would bend out of its way: so behind it stands a post that ends in a hydrogen,
BACK Å above the end of the chain.

Prints for every step how far the tool that moves has come, Å; the energy, eV; how hard it is pushed back, nN; and the bonds.
"""

import sys

import numpy as np

from both_at_once import PUSH, needle, taker, unit
from fast_quantum import Atoms, say

ENDS, FOOT = (0, 1), 2
DOWN = np.array([0.0, 0.0, -1.0])


def facing(way, room):
    """Axes of a tool that points against `way`, with one of its three arms as far towards `room` as it goes."""
    side = unit(room - (room @ way) * way)
    return np.stack([side, np.cross(way, side), way])


def post(high):
    """Something firm behind the chain: a carbon with four hydrogens, one of which touches it."""
    tip = np.array([-2.35, 0, high])
    ways = [np.array([-1 / 3, 8**0.5 / 3 * np.cos(turn), 8**0.5 / 3 * np.sin(turn)]) for turn in np.arange(3) * 2 * np.pi / 3]
    middle = tip - [1.09, 0, 0]
    return ["C", "H", "H", "H", "H"], np.array([middle, tip, *(middle + 1.09 * way for way in ways)]), [True, False] + [True] * 3


def main():
    helper, thief, out = sys.argv[1:4]
    lean = np.radians(float(sys.argv[4]) if len(sys.argv) > 4 else 0.0)
    open(out, "w").close()
    names, x, stiff = needle()
    hydrogen = len(names)
    names, x, stiff = names + ["H"], np.vstack([x, [0, 0, -1.06]]), stiff + [False]
    more, shape, held = post(float(sys.argv[5]) if len(sys.argv) > 5 else 0.6)
    names, x, stiff = names + more, np.vstack([x, shape]), stiff + held

    def drive(atoms, group, way, places, tag, bonds):
        """Moves a group of held atoms along `way` by so many Å in each step. Returns the energies."""
        base, energies = atoms.x[group].copy(), []
        for far in places:
            atoms.x[group] = base + far * way
            energies.append(atoms.relax(small=0.02, steps=900))
            slope = atoms.energy()[1]
            atoms.write(out, f"{tag} {far:.2f}")
            force = PUSH * float(slope[group].sum(axis=0) @ way)
            say(step=tag, come=round(float(far), 2), energy=round(energies[-1] - energies[0], 3), push=round(force, 2), **{n: atoms.distance(*b) for n, b in bonds.items()})
        return np.array(energies)

    # The helper comes, until it sits best.
    way = np.array([np.cos(lean), 0, -np.sin(lean)])
    more, shape, held = taker(helper)
    first = len(names)
    atoms = Atoms(names + more, np.vstack([x, 3.6 * way + shape @ facing(way, DOWN)]), stiff + held, 1)
    group = first + np.flatnonzero(held)
    bonds = {"helper": (0, first), "hydrogen": (0, hydrogen), "pair": ENDS, "foot": (1, FOOT)}
    places = np.arange(0, 2.05, 0.1)
    energies = drive(atoms, group, -way, places, "helper comes", bonds)
    best = int(energies.argmin())
    atoms.x[group] -= (places[best] - places[-1]) * way
    atoms.relax(small=0.01, steps=900)

    # The other taker comes along the bond of the hydrogen, and takes it away.
    along = unit(atoms.x[hydrogen] - atoms.x[0])
    more, shape, held = taker(thief)
    second = len(atoms.names)
    all_held = list(atoms.held) + held
    both = Atoms(atoms.names + more, np.vstack([atoms.x, atoms.x[hydrogen] + 3.2 * along + shape @ facing(along, -way)]), all_held, 0)
    robbers = second + np.flatnonzero(held)
    bonds["taken"] = (second, hydrogen)
    drive(both, robbers, -along, np.arange(0, 1.75, 0.1), "taker comes", bonds)
    drive(both, robbers, along, np.arange(0, 3.05, 0.25), "taker leaves", bonds)

    # The helper is pulled off.
    way = unit(way)
    drive(both, group, way, np.arange(0, 3.6, 0.1), "helper leaves", bonds)


if __name__ == "__main__":
    main()
