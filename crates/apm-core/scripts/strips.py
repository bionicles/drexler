"""How hard strips of alternating charge pull at a flat piece of diamond across a gap.

    uv run --with numpy --with scipy python strips.py

A hand has strips in its face, charged in turn to +V/2 and -V/2. Half of the face is covered with them, and hand and part are
diamond. The field is solved in two dimensions by finite differences, from the middle of one strip to the middle of the next, and the
pull is Maxwell's stress on a plane in the gap. Lengths are in distances from strip to strip (the pitch), so that one table serves
all sizes. Prints for each gap the pull in eps0 * (V / pitch)^2, and the work to take the part away from there in eps0 * V^2 / pitch.
Used in crates/apm-core/src/strategy/grip.rs and web/src/benches/pulling.ts.
"""

import numpy as np
from scipy.sparse import csc_matrix
from scipy.sparse.linalg import spsolve

DIAMOND = 5.7
COVERED = 0.5
GAPS = [0.05, 0.1, 0.15, 0.2, 0.3, 0.5, 1.0]


def pull(gap, part=DIAMOND, fine=80, thick=1.5):
    """The pull at this gap on a part with this dielectric constant, `fine` cells to a pitch."""
    cell = 1 / fine
    # Layers from below to above: hand, gap, part, vacuum. The gap has cells of its own height.
    across = max(4, round(gap * fine))
    layers = [(round(1.5 * fine), cell, DIAMOND), (across, gap / across, 1.0), (round(thick * fine), cell, part), (fine, cell, 1.0)]
    height = np.concatenate([np.full(count, high) for count, high, _ in layers])
    constant = np.concatenate([np.full(count, value) for count, _, value in layers])
    face, columns, rows = layers[0][0], fine + 1, len(height) + 1
    entries, given = [], np.zeros(columns * rows)
    for row in range(rows):
        below = (constant[row - 1], height[row - 1]) if row else (0, 1)
        above = (constant[row], height[row]) if row < rows - 1 else (0, 1)
        sideways = 0.5 * (below[0] * below[1] * (row > 0) + above[0] * above[1] * (row < rows - 1)) / cell
        for column in range(columns):
            here, x = row * columns + column, column * cell
            if row == face and (x <= COVERED / 2 + 1e-9 or x >= 1 - COVERED / 2 - 1e-9):
                entries.append((here, here, 1.0))
                given[here] = 0.5 if x < 0.5 else -0.5
                continue
            # At both ends, there is a strip's middle, and the field is the same on the other side.
            wide = 0.5 if column in (0, fine) else 1.0
            flows = [(here - columns, below[0] * wide * cell / below[1], row > 0), (here + columns, above[0] * wide * cell / above[1], row < rows - 1)]
            flows += [(here - 1, sideways, column > 0), (here + 1, sideways, column < fine)]
            entries += [(here, there, -flow) for there, flow, exists in flows if exists]
            entries.append((here, here, sum(flow for _, flow, exists in flows if exists)))
    row, column, value = zip(*entries)
    potential = spsolve(csc_matrix((value, (row, column)), (len(given),) * 2), given).reshape(rows, columns)
    middle = face + across // 2
    up = np.diff(potential[middle : middle + 2], axis=0)[0] / height[middle]
    along = np.diff(potential[middle : middle + 2].mean(0)) / cell
    return 0.5 * (np.trapezoid(up**2, dx=cell) - (along**2).sum() * cell)


def main():
    # Against a conductor, half of the voltage lies across the gap below each strip, and the edges add a little.
    simple = 0.5 * COVERED * (0.5 / 0.1) ** 2
    print(f"conductor at 0.1: {pull(0.1, part=1e4):.2f}, without edges {simple:.2f}")
    print("twice as fine at 0.1:", *(f"{pull(0.1, fine=fine):.3f}" for fine in (60, 120)))
    fine = np.concatenate([np.arange(0.05, 0.3, 0.025), np.arange(0.3, 1.01, 0.1)])
    pulls = np.array([pull(gap) for gap in fine])
    for gap in GAPS:
        # Between two gaps, the pull falls like an exponential.
        beyond = fine >= gap - 1e-9
        work = sum((a - b) * step / np.log(a / b) for a, b, step in zip(pulls[beyond], pulls[beyond][1:], np.diff(fine[beyond])))
        print(f"gap {gap:4.2f}: pull {pull(gap):7.4f}, work {work:.3f}")


if __name__ == "__main__":
    main()
