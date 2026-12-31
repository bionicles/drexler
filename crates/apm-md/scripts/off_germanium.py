"""A tool that closes the top of a block takes its hydrogen off a full germanium crystal: is there a hill?

    python learned.py serve                                             (in another window: see there)
    uv run --python 3.11 --with "numpy<2.3" off_germanium.py OUT.xyz [HEIGHT...]

Starts from the last picture of the second hydrogen in ../data/onto_germanium.xyz, without the taker: a pair of germanium atoms with a
hydrogen on each. The tool is a germanium atom on three carbons, as at the end of a cone of diamond. Its carbons are held where they are
if the germanium is HEIGHT Å above the hydrogen. All pictures of a way are relaxed at the same time, as in onto_germanium.py.
"""

import sys

import numpy as np

from learned import Learned
from onto_germanium import CRYSTAL, HOPS, PAIR, follow, hops, read

FIRST = 32  # the hydrogen that came before, on the other atom of the pair
GOALS = [-1.2, -0.9, -0.7, -0.5, -0.35, -0.2, -0.05, 0.1, 0.3, 0.6, 1.0]
STEEP = np.radians(70)  # between the axis of the tool and the bonds of its germanium
BONDS = 1.97, 1.095  # germanium to carbon, and carbon to hydrogen, Å


def tool(at, up):
    """A germanium atom with three methyl groups that point up and away."""
    across = np.cross(up, [0, 1, 0])
    across /= np.linalg.norm(across)
    atoms = [("Ge", at)]
    for turn in np.arange(3) * 2 * np.pi / 3 + np.pi / 2:
        bond = np.sin(STEEP) * (np.cos(turn) * across + np.sin(turn) * np.cross(up, across)) + np.cos(STEEP) * up
        carbon = at + BONDS[0] * bond
        side = np.cross(bond, up)
        side /= np.linalg.norm(side)
        atoms.append(("C", carbon))
        for angle in np.arange(3) * 2 * np.pi / 3:
            around = np.cos(angle) * side + np.sin(angle) * np.cross(bond, side)
            atoms.append(("H", carbon + BONDS[1] * (0.35 * bond + 0.937 * around)))
    return atoms


def main():
    out, *heights = sys.argv[1:]
    symbols, pictures = read("second")
    kept = [*range(CRYSTAL.stop), HOPS, FIRST]
    crystal = pictures["over"][kept]
    hydrogen, pair = CRYSTAL.stop, min(PAIR, key=lambda atom: np.linalg.norm(crystal[atom] - pictures["over"][HOPS]))
    up = (crystal[hydrogen] - crystal[pair]) * [0.35, 0.35, 0.0] / np.linalg.norm(crystal[hydrogen] - crystal[pair]) + [0, 0, 1]
    up /= np.linalg.norm(up)
    with_tool = lambda height: np.array([*crystal, *(place for _, place in tool(crystal[hydrogen] + height * up, up))])
    symbols = [symbols[atom] for atom in kept] + [symbol for symbol, _ in tool(up, up)]
    germanium = len(kept)
    held = [*CRYSTAL, *(germanium + 1 + 4 * arm for arm in range(3))]
    look = {"H-crystal": (hydrogen, pair), "H-tool": (hydrogen, germanium), "Ge-Ge": (pair, germanium)}
    field, hop = Learned(symbols, 1), hops(hydrogen, pair, germanium)
    for height in map(float, heights or [2.3]):
        start = [with_tool(height)] * len(GOALS)
        follow(field, f"tool {height} Å above", start, with_tool(5.5), GOALS, hop, look, out, held)


if __name__ == "__main__":
    main()
