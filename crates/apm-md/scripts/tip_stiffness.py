#!/usr/bin/env python3
"""Sideways stiffness of a small tool tip, (CH3)3C-C≡CH, from density functional theory.

    uv run --with pyscf --with scipy tip_stiffness.py

The three methyl groups are held. The outer carbon of C≡C is moved 0.1 Å to either side while the
inner carbon, the carbon it hangs from and the last hydrogen relax. B3LYP/def2-SVP gives 9.9 N/m.
`tests/stiffness.rs` compares the potential with this number.
"""

import numpy as np
from pyscf import dft, gto
from scipy.optimize import minimize

HARTREE, BOHR, NEWTON_PER_METRE = 27.211386, 0.529177, 16.02177
TIP, FREE, STEP = 2, [0, 1, 3], 0.1
density = None


def solve(symbols, places):
    """Energy in eV and gradient in eV/Å, starting from the last density."""
    global density
    field = dft.RKS(gto.M(atom=list(zip(symbols, places)), basis="def2-svp", verbose=0)).density_fit()
    field.xc, field.conv_tol = "b3lyp", 1e-9
    energy = field.kernel(density)
    density = field.make_rdm1()
    slope = field.nuc_grad_method()
    slope.verbose = 0
    return energy * HARTREE, slope.kernel() * HARTREE / BOHR


def geometry(q):
    """C3v places: central carbon, C≡C, hydrogen, then three methyl groups."""
    single, triple, arm, angle, ch, methyl = q
    symbols, places = ["C", "C", "C", "H"], [(0, 0, 0), (0, 0, single), (0, 0, single + triple)]
    places.append((0, 0, single + triple + 1.074))
    for k in range(3):
        around, tilt = 2 * np.pi * k / 3, np.radians(angle)
        along = np.array([np.sin(tilt) * np.cos(around), np.sin(tilt) * np.sin(around), np.cos(tilt)])
        side = np.array([-np.sin(around), np.cos(around), 0])
        up, bend = np.cross(side, along), np.radians(180 - methyl)
        symbols.append("C")
        places.append(arm * along)
        for m in range(3):
            # Staggered: one hydrogen points away from the triple bond.
            turn = 2 * np.pi * m / 3 + (np.pi if up[2] > 0 else 0)
            across = np.cos(turn) * up + np.sin(turn) * side
            symbols.append("H")
            places.append(arm * along + ch * (np.cos(bend) * along + np.sin(bend) * across))
    return symbols, np.array(places, float)


start, scale = np.array([1.475, 1.21, 1.55, 109.0, 1.10, 110.5]), np.array([0.02, 0.02, 0.02, 2.0, 0.02, 2.0])


def symmetric(z):
    q = start + z * scale
    energy, gradient = solve(*geometry(q))
    steps = np.eye(6) * 1e-3
    slopes = [np.sum(gradient * (geometry(q + d)[1] - geometry(q - d)[1]) / 2e-3) for d in steps]
    return energy, slopes * scale


found = minimize(symmetric, np.zeros(6), jac=True, method="BFGS", options={"gtol": 1e-3})
symbols, rest = geometry(start + found.x * scale)


def pushed(step):
    """Force on the tip along x when it is held `step` Å to the side."""
    places = rest.copy()
    for atom, share in [(TIP, 1.0), (1, 0.5), (3, 1.5)]:
        places[atom, 0] += share * step
    begin, forces = places[FREE].copy(), None

    def relaxing(z):
        nonlocal forces
        places[FREE] = begin + 0.05 * z.reshape(-1, 3)
        energy, gradient = solve(symbols, places)
        forces = -gradient
        return energy, 0.05 * gradient[FREE].ravel()

    end = minimize(relaxing, np.zeros(3 * len(FREE)), jac=True, method="BFGS", options={"gtol": 2e-4, "maxiter": 20})
    relaxing(end.x)
    return forces[TIP, 0]


print(f"sideways {(pushed(-STEP) - pushed(STEP)) / (2 * STEP) * NEWTON_PER_METRE:.1f} N/m")
