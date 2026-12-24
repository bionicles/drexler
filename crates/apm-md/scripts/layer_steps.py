#!/usr/bin/env python3
"""Compares a few steps of the layer in the potential and in density functional theory.

    uv run --with pyscf --with scipy layer_steps.py CLUSTER_PROGRAM STAGES... > out.json

CLUSTER_PROGRAM is the built `cluster` example, STAGES are the stages that `bake-md` stores. Each
step is cut out of the layer with the surface atoms around it. Cut C-C bonds end in hydrogens,
which are held; everything else relaxes. UB3LYP/def2-SVP, no correction for zero-point energy.
Geometries go to the current folder.
"""

import json
import pathlib
import subprocess
import sys

import numpy as np
from pyscf import dft, gto
from scipy.optimize import minimize

HARTREE, BOHR = 27.211386, 0.529177
# Ångström per unit of the minimiser, which keeps its first step short.
SCALE = 0.2
# Most steps of a relaxation, which starts from the geometry of the potential.
STEPS = 40
STEP, COLUMNS, ROWS = 3.557 / 2**0.5, 9, 10
EDGES = np.array([COLUMNS * STEP, ROWS * STEP * 0.75**0.5, 70.0])


def wrap(d):
    return d - EDGES * np.round(d / EDGES)


def place(column, row):
    return column % COLUMNS, row % ROWS


def lowers(p):
    i, r = p
    return [p, place(i + 1, r), place(i + r % 2, r + 1)]


def cut(stage, pair, surrounding):
    """The atoms around `pair`, with hydrogens for everything beyond, as (symbol, place, held)."""
    alone = surrounding == "Alone"
    names, places = [], np.array(stage["after"]["positions"])
    for identity in stage["after"]["identities"]:
        if isinstance(identity, dict):
            carbon, p = identity["Carbon"]
            names.append((carbon, p["column"], p["row"]))
        else:
            names.append(identity)
    origin = names.index(("S", *pair))
    places = places[origin] + wrap(places - places[origin])
    around = [pair] if alone else lowers(pair)
    core = {(carbon, *q) for carbon in "SA" for q in around} | {("B", *pair)}
    kept = {i for i, name in enumerate(names) if name in core}
    near = lambda i, reach: np.flatnonzero(np.linalg.norm(places - places[i], axis=1) < reach)
    # Carbons below: those that link two of the surface atoms, or all of a lone one.
    links = [i for i, name in enumerate(names) if name == "Substrate" and places[i, 2] > -1.5]
    kept |= {i for i in links if sum(j in kept and names[j][0] == "S" for j in near(i, 1.8)) > (0 if alone else 1)}
    atoms = []
    for i in sorted(kept):
        atoms.append(("C", places[i], 0))
        for j in near(i, 1.95):
            if j == i or j in kept:
                continue
            d = places[j] - places[i]
            length = np.linalg.norm(d)
            if names[j] == "Hydrogen":
                if length < 1.35:
                    atoms.append(("H", places[j], 0))
            else:
                atoms.append(("H", places[i] + d / length * 1.09, 1))
    return atoms


def potential(atoms):
    text = "\n".join(f"{s} {x[0]} {x[1]} {x[2]} {held}" for s, x, held in atoms)
    lines = subprocess.run([sys.argv[1]], input=text, capture_output=True, text=True, check=True).stdout.splitlines()
    rows = [line.split() for line in lines[1:]]
    return float(lines[0]), [(r[0], np.array(r[1:4], float), int(r[4])) for r in rows]


def theory(atoms, spin, label):
    symbols, held = [a[0] for a in atoms], np.array([a[2] for a in atoms], bool)
    places, density = np.array([a[1] for a in atoms]), None
    # Kept after every step, so that a relaxation can go on where it was stopped.
    stored = pathlib.Path(label.replace(" ", "-") + ".npy")
    if stored.exists():
        places = np.load(stored)
    best = [np.inf, places, 0.0]

    def solve(z):
        nonlocal density
        places[~held] = SCALE * z.reshape(-1, 3)
        molecule = gto.M(atom=list(zip(symbols, places)), basis="def2-svp", spin=spin, verbose=0)
        field = dft.UKS(molecule).density_fit()
        field.xc, field.conv_tol, field.max_cycle = "b3lyp", 1e-7, 150
        field.grids.level = 2
        energy = field.kernel(density)
        density = field.make_rdm1()
        slope = field.nuc_grad_method()
        slope.verbose = 0
        gradient = slope.kernel() * HARTREE / BOHR
        if energy * HARTREE < best[0]:
            best[:] = energy * HARTREE, places.copy(), np.abs(gradient[~held]).max()
            np.save(stored, places)
        print(label, f"{energy * HARTREE:.3f} {np.abs(gradient[~held]).max():.3f}", field.converged, file=sys.stderr, flush=True)
        return energy * HARTREE, SCALE * gradient[~held].ravel()

    minimize(solve, places[~held].ravel() / SCALE, jac=True, method="L-BFGS-B", options={"maxiter": STEPS, "ftol": 1e-7, "gtol": 0.05 * SCALE})
    return best[0], [(s, x, h) for s, x, h in zip(symbols, best[1], held)], best[2]


def carbons(atoms):
    """Pairs of bonded carbons, as indices among the carbons, with lengths."""
    x = [a[1] for a in atoms if a[0] == "C"]
    d = [(i, j, float(np.linalg.norm(x[i] - x[j]))) for i in range(len(x)) for j in range(i)]
    return [(i, j, round(r, 3)) for i, j, r in d if r < 1.95]


stages = [json.loads(line) for name in sys.argv[2:] for line in open(name)]


def after(kind, carbon, surrounding, which=0):
    """The first pair of this surrounding, and the state after its encounter."""
    found = [s for s in stages if s["surrounding"] == surrounding]
    group = sorted({s["group"] for s in found})[which]
    steps = [s for s in found if s["group"] == group]
    pair = next(s["encounter"]["place"] for s in steps if s["encounter"]["kind"] == "Lay")
    state = next(s for s in steps if (s["encounter"]["kind"], s["encounter"]["carbon"]) == (kind, carbon))
    return state, (pair["column"], pair["row"])


ethynyl = [("C", np.zeros(3), 0), ("C", np.array([0, 0, 1.21]), 0), ("H", np.array([0, 0, 2.27]), 0)]
ethyne = ethynyl + [("H", np.array([0, 0, -1.06]), 0)]
# Name, state before, state after, what is added, unpaired electrons before and after.
CASES = [
    ("Alone", ("Take", "S"), ("Give", "B"), [(ethynyl, 1)], 1, 0),
    ("Corner", ("Take", "A"), ("Give", "A"), [(ethyne, 0)], 1, 1),
]
parts, results = {}, []
for name, first, last, added, spin_before, spin_after in CASES:
    if not any(s["surrounding"] == name for s in stages):
        continue
    result = {"surrounding": name}
    energies = {"potential": [], "theory": [], "potential_from_theory": []}
    for label, step, spin in [("before", first, spin_before), ("after", last, spin_after)]:
        state, pair = after(*step, name)
        atoms = cut(state, pair, name)
        energy, relaxed = potential(atoms)
        energies["potential"].append(energy)
        result[f"{label}_atoms"] = len(atoms)
        result[f"{label}_bonds_potential"] = carbons(relaxed)
        energy, relaxed, force = theory(relaxed, spin, f"{name} {label}")
        result[f"{label}_force_theory"] = round(float(force), 3)
        energies["theory"].append(energy)
        # The potential may have another minimum there, with open bonds paired up or not.
        energies["potential_from_theory"].append(potential(relaxed)[0])
        result[f"{label}_bonds_theory"] = carbons(relaxed)
    for kind in energies:
        method, total = kind.split("_")[0], 0.0
        for atoms, spin in added:
            key = (method, len(atoms))
            if key not in parts:
                parts[key] = (potential(atoms) if method == "potential" else theory(atoms, spin, f"part {len(atoms)}"))[0]
            total += parts[key]
        result[f"{kind}_ev"] = round(energies[kind][1] - energies[kind][0] - total, 3)
    results.append(result)
    print(json.dumps(result), file=sys.stderr, flush=True)
print(json.dumps(results, indent=2))
