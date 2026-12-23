#!/usr/bin/env python3
"""Regenerates tests/data/lammps_*.txt with LAMMPS as an independent reference.

    uv venv v && uv pip install -p v lammps mpich numpy
    curl -O https://raw.githubusercontent.com/lammps/lammps/stable_22Jul2025/potentials/CH.rebo
    LD_LIBRARY_PATH=v/lib v/bin/python make_lammps_reference.py CH.rebo ../tests/data

The committed files were written with LAMMPS 22 Jul 2025 (Update 4). Lengths are in angstrom,
energies in eV.
"""

import pathlib
import sys
import tempfile

import numpy as np
from lammps import lammps

RNG = np.random.default_rng(11)
MIN_DISTANCE = {"CC": 1.25, "CH": 0.95, "HC": 0.95, "HH": 0.75}


def evaluate(atoms, style, potential, box=60.0):
    """Energy and forces of an isolated cluster."""
    lmp = lammps(cmdargs=["-log", "none", "-screen", "none"])
    half = box / 2
    lmp.commands_string(f"""
        units metal
        atom_style atomic
        atom_modify map array
        region box block -{half} {half} -{half} {half} -{half} {half}
        create_box 2 box
        mass 1 12.011
        mass 2 1.008""")
    for symbol, (x, y, z) in atoms:
        lmp.command(f"create_atoms {'CH'.index(symbol) + 1} single {x} {y} {z}")
    lmp.commands_string(f"pair_style {style}\npair_coeff * * {potential} C H\nrun 0")
    n = lmp.get_natoms()
    order = np.argsort(lmp.numpy.extract_atom("id")[:n])
    forces = lmp.numpy.extract_atom("f")[:n][order].copy()
    energy = lmp.get_thermo("pe")
    lmp.close()
    return energy, forces


def random_cluster(count, hydrogen_fraction, radius):
    """Random points in a sphere, kept apart only by a hard core: most bonds are half formed."""
    atoms = []
    while len(atoms) < count:
        symbol = "H" if RNG.random() < hydrogen_fraction else "C"
        x = RNG.normal(size=3)
        x *= radius * RNG.random() ** (1 / 3) / np.linalg.norm(x)
        if all(np.linalg.norm(x - y) > MIN_DISTANCE[symbol + s] for s, y in atoms):
            atoms.append((symbol, x))
    return atoms


def ring(count, radius, z, phase=0.0):
    angles = np.arange(count) * 2 * np.pi / count + phase
    return [np.array([radius * np.cos(a), radius * np.sin(a), z]) for a in angles]


MOLECULES = {
    "H2": [("H", np.array([0, 0, z])) for z in (0.0, 0.74)],
    "CH4": [("C", np.zeros(3)), ("H", np.array([0, 0, 1.09]))]
    + [("H", x) for x in ring(3, 1.0277, -0.3633)],
    "C2H2": [(s, np.array([0, 0.01, z])) for s, z in zip("CCHH", (0, 1.21, -1.06, 2.27))],
    "C2H4": [("C", np.array([0, 0, z])) for z in (-0.66, 0.66)]
    + [("H", np.array([x, 0, z])) for x in (-0.93, 0.93) for z in (-1.23, 1.23)],
    "C2H6": [("C", np.array([0, 0, z])) for z in (-0.77, 0.77)]
    + [("H", x) for x in ring(3, 1.03, -1.16) + ring(3, 1.03, 1.16, np.pi / 3)],
    "C6H6": [("C", x) for x in ring(6, 1.4, 0)] + [("H", x) for x in ring(6, 2.49, 0)],
}


def shaken(name, noise):
    return [(s, x + noise * RNG.normal(size=3)) for s, x in MOLECULES[name]]


def twisted_ethene(angle):
    cos, sin = np.cos(angle), np.sin(angle)
    turn = np.array([[cos, -sin, 0], [sin, cos, 0], [0, 0, 1]])
    return [(s, turn @ x if x[2] > 0 else x) for s, x in MOLECULES["C2H4"]]


def pair(a, b, distance, noise=0.02):
    """Two molecules side by side, with every contact beyond the potential minimum but closer than
    about 2.2 sigma, where LAMMPS starts to fade the tail out."""
    return shaken(a, noise) + [(s, x + [distance, 0, 0.2]) for s, x in shaken(b, noise)]


def write(path, style, potential, cases):
    with open(path, "w") as out:
        out.write(f"# LAMMPS 22 Jul 2025, pair_style {style}: see scripts/make_lammps_reference.py\n")
        for name, atoms in cases:
            atoms = [(s, np.round(x, 6)) for s, x in atoms]
            energy, forces = evaluate(atoms, style, potential)
            out.write(f"case {name} {energy:.10f}\n")
            for (symbol, x), f in zip(atoms, forces):
                out.write(f"{symbol} " + " ".join(f"{v:.6f}" for v in x))
                out.write(" " + " ".join(f"{v:.8f}" for v in f) + "\n")


def main():
    potential, out = sys.argv[1], pathlib.Path(sys.argv[2])
    cases = [
        (f"dense{k}", random_cluster(14, h, 2.5 + 0.1 * k))
        for k, h in enumerate([0, 0.3, 0.5, 0.5, 0.8, 1])
    ]
    cases += [(f"sparse{k}", random_cluster(12, 0.4, 3.1)) for k in range(4)]
    cases += [(f"{m}+{s}", shaken(m, s)) for m in MOLECULES for s in (0.0, 0.05, 0.15)]
    cases += [("twist", twisted_ethene(0.7))]
    write(out / "lammps_rebo.txt", "rebo", potential, cases)

    # The same bond parameters, read by the style that adds dispersion. That style hard-codes other
    # P_CC(0,2), (1,1) and (2,0) values, which none of these molecules reach.
    with tempfile.NamedTemporaryFile("w", suffix=".airebo") as relabelled:
        text = pathlib.Path(potential).read_text()
        relabelled.write(text.replace("REBO2 Brenner", "AIREBO Brenner", 1))
        relabelled.flush()
        far = [
            ("H2-H2", pair("H2", "H2", 3.4)),
            ("C2H2-H2", pair("C2H2", "H2", 3.7)),
            ("C2H2-C2H2", pair("C2H2", "C2H2", 4.0)),
        ]
        write(out / "lammps_airebo.txt", "airebo 3.0 1 0", relabelled.name, far)


if __name__ == "__main__":
    main()
