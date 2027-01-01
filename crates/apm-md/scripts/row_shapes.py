"""GFN2 shapes for a driven handle or a resting row. Units Å, eV and nN."""

import numpy as np
from scipy.constants import elementary_charge, physical_constants
from scipy.optimize import minimize
from scipy.spatial.distance import cdist

from fast_quantum import BOHR, HARTREE, NUMBER, Calculator

# BIPM 2019, https://www.bipm.org/en/publications/si-brochure
NN = elementary_charge / 1e-10 / 1e-9


def coordinates(x, mobile):
    """Scale the optimizer's steps along stiff bonds. This matrix adds no energy or force."""
    h = np.eye(x.size) * 0.45
    for i, j in zip(*np.where(np.triu(cdist(x, x) < 2.8, 1))):
        v = x[i] - x[j]
        r = np.linalg.norm(v)
        k = 4 * np.eye(3) + 25 * np.outer(v, v) / r**2 if r < 1.8 else 0.3 * np.eye(3)
        for p, s in ((i, 1), (j, -1)):
            for q, t in ((i, 1), (j, -1)):
                h[3*p:3*p+3, 3*q:3*q+3] += s*t*k
    mask = np.repeat(mobile, 3)
    return np.linalg.inv(np.linalg.cholesky(h[mask][:, mask])).T


class Relax:
    """Bannwarth et al. 2019, doi:10.1021/acs.jctc.8b01176. Electronic smearing as in fast_quantum.py.
    Nuclei do not shake. Reuse the last electronic solution only while atoms stay in the same order.
    """

    def __init__(self, names, x, fixed, cell=None):
        self.free = np.array([i not in fixed for i in range(len(x))])
        numbers = np.array([NUMBER[n] for n in names])
        pbc = {} if cell is None else dict(lattice=cell/BOHR, periodic=np.ones(3, bool))
        self.model = Calculator("GFN2-xTB", numbers, x/BOHR, uhf=int(sum(numbers) % 2), **pbc)
        self.model.set("verbosity", 0)
        self.model.set("temperature", 1500 * physical_constants["Boltzmann constant in eV/K"][0] / HARTREE)
        self.model.set("max-iter", 400)
        self.result = None

    def run(self, x, bias=None, tol=0.01):
        """Update only mobile atoms. Return the electronic energy without any imposed restraint."""
        base = x[self.free].copy()
        scale = coordinates(x, self.free)

        def evaluate(step):
            x[self.free] = base + (scale @ step).reshape(-1, 3)
            self.model.update(x / BOHR)
            self.result = self.model.singlepoint(self.result)
            self.energy = float(self.result.get("energy")) * HARTREE
            gradient = self.result.get("gradient") * HARTREE / BOHR
            extra = bias(x, gradient) if bias else 0.
            g = gradient[self.free].ravel()
            self.residual = float(np.max(abs(g)))
            return self.energy + extra, g @ scale

        result = minimize(evaluate, np.zeros(base.size), jac=True, method="L-BFGS-B",
                          options=dict(maxiter=200, gtol=tol, ftol=1e-12, maxcor=15))
        if not result.success or self.residual > 0.12:
            raise RuntimeError(f"{result.message}, residual {self.residual:.3g} eV/Å")
        return self.energy


def restraint(x, gradient, distances, target):
    """Scan a C–C distance or a difference of two C–C distances. Only for resting pairs."""
    total = -target
    terms = []
    for sign, (i, j) in zip((1, -1), distances):
        v = x[i] - x[j]
        r = np.linalg.norm(v)
        total += sign * r
        terms.append((i, j, sign * v/r))
    # Numerical spring in eV/Å². Report actual distances and omit the spring energy.
    stiffness = 30.
    for i, j, direction in terms:
        gradient[i] += stiffness * total * direction
        gradient[j] -= stiffness * total * direction
    return stiffness * total**2/2
