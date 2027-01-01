#!/usr/bin/env python3
"""How a whole row of bolts bears a pull when some are missing: a crack in a joint between two elastic bodies.

    uv run --python 3.11 --with numpy latch_row.py

Both sides are hollow frames, treated as even, elastic matter. Bolts tie them together, one in every tile. A bolt bears more the
further it is drawn, up to its peak, and then less, until it is off. The pull far away rises until the first bolt beside the gap
reaches its peak; from there on, the gap runs by itself. The answer is that pull, and the energy per area that the row resists
with, by Griffith's rule.
"""

import numpy as np

# Of the frame that is 5 % solid, Pa; and Poisson's ratio.
FRAME, NU = 5.83e9, 0.3
# Distance between bolts, m; force at the peak, N; area of a tile, m²; work to pull one bolt off, J.
APART, PEAK, TILE, WORK = 11.1e-9, 471e-9, 55.4e-18, 3.33e-16
# What a hard stop asks for, Pa; and the energy to tear the hollow blocks themselves, J/m².
DESIGN, HOLLOW = 1.5e6, 7.0
PLANE = FRAME / (1 - NU**2)


def strength(missing, n, stiff_at):
    """The pull at which the first bolt beside `missing` of `n` reaches its peak, Pa, and how exact that is. `stiff_at` is the
    opening at the peak, m."""
    top = PEAK / TILE
    stiff = top / stiff_at
    k = 2 * np.pi * np.abs(np.fft.fftfreq(n, APART))
    holds = np.ones(n, bool)
    holds[(n - missing) // 2 : (n - missing) // 2 + missing] = False
    # A pull of 1 far away. The opening u obeys  PLANE/4 |k| u + (what the bolts bear) = 1.
    force = lambda u: np.fft.ifft(0.25 * PLANE * k * np.fft.fft(u)).real + np.where(holds, stiff * u, 0.0)
    soften = lambda r: np.fft.ifft(np.fft.fft(r) / (0.25 * PLANE * k + stiff * max(0.02, 1 - missing / n))).real
    u, right = np.zeros(n), np.ones(n)
    r = right - force(u)
    z = soften(r)
    p, old = z, r @ z
    for _ in range(4000):
        q = force(p)
        a = old / (p @ q)
        u, r = u + a * p, r - a * q
        if np.abs(r).max() < 1e-7:
            break
        z = soften(r)
        new = r @ z
        p, old = z + new / old * p, new
    return top / (stiff * u[holds].max()), np.abs(r).max()


def main():
    print(f"energy of the bolts alone: {WORK / TILE:.2f} J/m²; peak {PEAK / TILE / 1e9:.1f} GPa over a tile")
    for stiff_at in (0.1e-9, 0.3e-9, 1.0e-9):
        for missing in (1, 4, 16, 64, 256, 1024):
            pull, left = strength(missing, 16 * max(missing, 64), stiff_at)
            half = 0.5 * missing * APART
            tough = pull**2 * np.pi * half / PLANE
            print(f"peak at {stiff_at * 1e9:.1f} nm, {missing:5} missing: bears {pull / 1e6:7.0f} MPa, resists with {tough:6.1f} J/m² (rest {left:.0e})")
        for flaw, edge, where in ((0.5e-3, 1.0, "1 mm inside"), (1e-3, 1.12, "1 mm from an edge")):
            row, block = (np.sqrt(energy * PLANE / (np.pi * flaw)) / edge / 1e6 for energy in (tough, HOLLOW))
            print(f"   {where}: the row bears {row:.1f} MPa, the blocks {block:.1f}, wanted {DESIGN / 1e6:.1f}")


if __name__ == "__main__":
    main()
