"""Two-layer energies on periodic row_edge paths. Run with the quantum Python.

close_slab.py PREFIX WORK SHELL TAG ... [--hybrid]
PREFIX is the file stem before -open.npz. Coordinates in Å, energies in eV
except for the PySCF total (hartree).
"""
import argparse
import json
from collections import Counter
from pathlib import Path

import numpy as np
from pyscf import gto, lib
from scipy.spatial.distance import pdist

from fast_quantum import HARTREE
from row_dft import calculate
from row_edge import slab
from row_rates import EV
from row_shapes import Relax
from two_rounds import CH, neighbours, place, unit

CORE = {(i, 0, 1) for i in range(3, 7)} | {(4, 0, 0), (5, 1, 0)}


def shell(depth):
    sites = set(shell(depth-1)) if depth else CORE.copy()
    if depth:
        sites.update({o for s in sites for o in neighbours(s) if o[2] <= 1})
    # Keep carbons shared by two boundary atoms so that caps cannot collide.
    while True:
        ends = Counter(o for s in sites for o in neighbours(s) if o[2] <= 1 and o not in sites)
        shared = {o for o, n in ends.items() if n > 1}
        if not shared:
            return sorted(sites, key=lambda s: (-s[2], abs(s[1]), s[1], s[0]))
        sites.update(shared)


def cluster(length, x, depth):
    names, ideal, _, index, cell = slab(length, True)
    assert len(names) == len(x)
    start = min(s[0] for s in index)
    displacement = x - ideal
    displacement -= np.rint(displacement / cell.diagonal()) * cell.diagonal()

    def image(s):
        i, j, k = s
        a = index[start + (i-start) % length, j % 2, k]
        return place(s) + displacement[a]

    sites = shell(depth)
    atoms = [('C', image(s)) for s in sites]
    for s in sites:
        for o in neighbours(s):
            if o in sites or (o[2] == 2 and s[1] == 0):
                continue
            # On the covered row retain its actual surface hydrogen.
            if o[2] == 2:
                delta = ideal - place(o)
                delta -= np.rint(delta / cell.diagonal()) * cell.diagonal()
                h = np.argmin(np.linalg.norm(delta, axis=1))
                assert names[h] == 'H'
                cap = place(o) + delta[h] + displacement[h]
            else:
                cap = image(s) + CH * unit(image(o) - image(s))
            atoms.append(('H', cap))
    if pdist([p for _, p in atoms]).min() < 0.95:
        raise ValueError("Check boundary hydrogens")
    return atoms, [sites.index(s) for s in CORE], sum(s[1:] == (0, 1) for s in sites)


def layers(full, atoms, core, row, tag, dm=None, hybrid=False, checkpoint=None):
    names, xyz = zip(*atoms)
    low = Relax(names, np.array(xyz), set()).model.singlepoint()
    cut = float(low.get("energy")) * HARTREE
    print(tag, len(atoms), full, cut, flush=True)
    # Store fitted integrals once. Direct J reserves a large buffer per thread.
    with lib.temporary_env(gto.Mole, incore_anyway=True):
        dm, data = calculate(tag, atoms, dm, hybrid, core, row, checkpoint)
    # ONIOM, Svensson et al. 1996, doi:10.1021/jp962071j.
    data.update(atoms=len(atoms), slab=full, cut=cut, energy=full-cut+EV*data["total"])
    return dm, data


def run(prefix, work, depth, tags, hybrid, guess=None):
    work.mkdir(parents=True, exist_ok=True)
    dm = None
    for tag in tags:
        key = f"{prefix.name}-{depth}-{'hybrid' if hybrid else 'r2scan'}-{tag}"
        result, seed = work/f"{key}.json", work/f"{key}.npy"
        if result.exists():
            dm = np.load(seed)
            continue
        if guess:
            other = guess.parent/f"{guess.name}-{depth}-r2scan-{tag}.npy"
            if other.exists():
                dm = np.load(other)
        with np.load(f"{prefix}-{tag}.npz") as a:
            assert a["periodic"] and not a["load"]
            length = int(prefix.name[1:])
            atoms, core, row = cluster(length, a["x"], depth)
            full = float(a["energy"])
        dm, data = layers(full, atoms, core, row, tag, dm, hybrid)
        data.update(length=length, shell=depth)
        np.save(seed, dm)
        result.write_text(json.dumps(data)+"\n")
        print(data, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("prefix", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("depth", type=int)
    parser.add_argument("tags", nargs="+")
    parser.add_argument("--hybrid", action="store_true")
    parser.add_argument("--guess", type=Path, help="prefix of equivalent r²SCAN density files")
    run(**vars(parser.parse_args()))
