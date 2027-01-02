"""Judge the results of warm_row.py: warm_judge.py RUN.npz ...

Does the pair stand on its two feet, hold every neighbour that is there, and has the
tool let go? The two ends are the same kind of atom, so it does not matter which is
which. Distances are means over the last twelve pictures.
"""
import sys
from pathlib import Path

import numpy as np

CELL = np.array([5 * 3.567 / 2**.5, 2 * 3.567, 30.])
# For each end: its foot and its neighbour.
PLACES = ((140, 42), (129, 37))


def judge(pictures, ids, names):
    """Right or not, the distances that should be bonds, and the bonds that should not be there."""
    at = {int(i): k for k, i in enumerate(ids)}

    def apart(a, b):
        gap = pictures[:, at[a]] - pictures[:, at[b]]
        return float(np.linalg.norm(gap - np.round(gap / CELL) * CELL, axis=-1).mean())

    def wanted(order):
        return {(end, other): apart(end, other) for end, place in zip(order, PLACES) for other in place
                if other in at and names[at[other]] == 'C'}

    bonds = min(wanted((45, 46)), wanted((46, 45)), key=lambda all_: sum(all_.values()))
    tool = min(apart(ge, end) for ge in (0, 1) for end in (45, 46))
    extra = {(end, i): apart(end, i) for end in (45, 46) for i in at
             if i not in (0, 1, 45, 46) and (end, i) not in bonds and apart(end, i) < 1.9}
    return max(bonds.values()) < 1.75 and tool > 3, bonds, tool, extra


def main():
    for path in map(Path, sys.argv[1:]):
        run = np.load(path)
        print(path.stem)
        for copy in range(run['x'].shape[1]):
            good, bonds, tool, extra = judge(run['x'][-12:, copy].astype(float), run['ids'], run['names'])
            say = ', '.join(f'{a}-{b} {d:.2f}' for (a, b), d in bonds.items())
            more = ''.join(f', also {a}-{b} {d:.2f}' for (a, b), d in extra.items())
            print(f"  {copy}: {'in place' if good else 'wrong'}: {say}, tool {tool:.2f} Å away{more}")


if __name__ == '__main__':
    main()
