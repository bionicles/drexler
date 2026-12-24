#!/usr/bin/env python3
"""Pulls H3X-C≡CH apart at the X-C bond with density functional theory, for X = C and Ge.

    uv run --with pyscf --with scipy ge_c_bond.py C [b3lyp def2-svp]
    uv run --with pyscf --with scipy ge_c_bond.py Ge

Prints the length, stiffness and breaking force of the bond, which `scenario::placement` uses for
its stand-in for germanium. At each length everything else relaxes within C3v symmetry. The
electrons may lose their pairing (unrestricted, broken-symmetry). Results with B3LYP/def2-SVP:

    X   length   stiffness   breaking force     energy without zero-point motion
    C   1.459 Å  535 N/m     7.7 nN at +0.45 Å  5.75 eV
    Ge  1.910 Å  307 N/m     5.5 nN at +0.55 Å  5.04 eV

The energies are for a CH3 and a GeH3 group. In the cage of a real tool the C-C≡C bond is weaker,
and the published ratio of the two energies is 0.95 instead of 0.875.
"""

import sys

import numpy as np
from pyscf import dft, gto
from scipy.optimize import minimize

HARTREE, BOHR, NANONEWTON = 27.211386, 0.529177, 1.602177
element = sys.argv[1]
functional, basis = (sys.argv[2:] + ["b3lyp", "def2-svp"])[:2] if len(sys.argv) > 3 else ("b3lyp", "def2-svp")
density = {}


def geometry(p, r):
    """Atoms for C≡C and C-H lengths, X-H length and H-X-C angle `p`, and X-C length `r`."""
    cc, ch, xh, angle = p
    atoms = [(element, (0, 0, 0)), ("C", (0, 0, r)), ("C", (0, 0, r + cc)), ("H", (0, 0, r + cc + ch))]
    for k in range(3):
        around, tilt = 2 * np.pi * k / 3, np.radians(angle)
        across = np.sin(tilt)
        atoms.append(("H", (xh * across * np.cos(around), xh * across * np.sin(around), xh * np.cos(tilt))))
    return atoms


def solve(atoms, spin, key, unpair=False):
    """Energy in eV and gradient in eV/Å, starting from the last density stored under `key`."""
    field = dft.UKS(gto.M(atom=atoms, basis=basis, spin=spin, verbose=0)).density_fit()
    field.xc, field.conv_tol = functional, 1e-9
    energy = field.kernel(density.get(key))
    if unpair:
        # Mix the frontier orbitals in opposite ways for the two spins and see if that is lower.
        orbitals, highest = [c.copy() for c in field.mo_coeff], field.nelec[0] - 1
        for c, sign in zip(orbitals, (1, -1)):
            up, down = c[:, highest].copy(), c[:, highest + 1].copy()
            c[:, highest] = np.cos(0.5) * up + sign * np.sin(0.5) * down
        paired = field.make_rdm1()
        if field.kernel(field.make_rdm1(orbitals, field.mo_occ)) > energy:
            energy = field.kernel(paired)
    if not field.converged:
        field = field.newton()
        energy = field.kernel()
    density[key] = field.make_rdm1()
    slope = field.nuc_grad_method()
    slope.verbose = 0
    return energy * HARTREE, slope.kernel() * HARTREE / BOHR


def relax(shape, start, scale, spin, key):
    """Minimises the energy of `shape(q)` over the internal coordinates `q`."""
    start, scale = np.array(start, float), np.array(scale)
    place = lambda q: np.array([x for _, x in shape(q)])

    def target(z):
        q = start + z * scale
        energy, gradient = solve(shape(q), spin, key)
        steps = np.eye(len(q)) * 1e-3
        by_coordinate = [np.sum(gradient * (place(q + d) - place(q - d)) / 2e-3) for d in steps]
        return energy, by_coordinate * scale

    found = minimize(target, np.zeros(len(start)), jac=True, method="BFGS", options={"gtol": 3e-4})
    return found.fun, start + found.x * scale


SCALE = [0.02, 0.02, 0.02, 2.0]
length, xh = {"C": (1.46, 1.09), "Ge": (1.90, 1.53)}[element]
rest, q = relax(lambda q: geometry(q[:-1], q[-1]), [1.21, 1.07, xh, 110, length], SCALE + [0.02], 0, "whole")
p, length = q[:-1], q[-1]
ethynyl, _ = solve(geometry(p, length)[1:4], 1, "ethynyl")
group = lambda q: [atom for i, atom in enumerate(geometry([p[0], p[1], *q], length)) if i not in (1, 2, 3)]
radical, _ = relax(group, p[2:], SCALE[2:], 1, "radical")
print(f"length {length:.4f} Å, energy {ethynyl + radical - rest:.3f} eV", flush=True)

energies = {}
for stretch in [-0.1, -0.05, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7]:
    r = length + stretch
    if stretch > 0.35:
        solve(geometry(p, r), 0, "whole", unpair=True)
    energy, p = relax(lambda q: geometry(q, r), p, SCALE, 0, "whole")
    energies[stretch] = energy - rest
    print(f"{stretch:+.2f} Å: {energies[stretch]:.4f} eV", flush=True)
e = energies
curvature = (16 * (e[-0.05] + e[0.05]) - e[-0.1] - e[0.1]) / (12 * 0.05**2)
forces = [(e[b] - e[a]) / (b - a) * NANONEWTON for a, b in zip(list(e)[3:], list(e)[4:])]
print(f"stiffness {10 * NANONEWTON * curvature:.0f} N/m, breaking force {max(forces):.1f} nN")
