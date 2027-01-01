"""Extend the eight-site path by two intact pairs, with the same two-row repeat.

close_path.py INPUT_DIR WORK [--relax]
The fixed path repeats the two columns at either end. With --relax, optimize
at each distance difference, releasing the restraint at the three rests.
"""
import argparse
from pathlib import Path

import numpy as np

from fast_quantum import BOHR, HARTREE
from row_edge import slab
from row_shapes import Relax, restraint
from two_rounds import LONGEST, norm


def tags(source):
    yield "open"
    for i in (1, 2):
        scans = list(source.glob(f"p8-foot{i}-*.npz"))
        for j in range(len(scans)):
            yield f"foot{i}-{j}"
        yield f"free{i}"


def extend(x):
    # Match the ideal lattice, including attached H, before carrying over distortions.
    names, ideal, _, _, cell = slab(8, True)
    more, target, *_ = slab(12, True)
    delta = target[:, None] - ideal[None]
    delta -= cell.diagonal() * np.rint(delta / cell.diagonal())
    dist = np.linalg.norm(delta, axis=-1)
    index = dist.argmin(axis=1)
    assert dist.min(axis=1).max() < 1e-8 and list(np.array(names)[index]) == more
    return target + (x - ideal)[index]


def network(names, x, cell):
    delta = x[:, None] - x[None]
    delta -= cell.diagonal() * np.rint(delta / cell.diagonal())
    d = np.linalg.norm(delta, axis=-1)
    return {(i, j) for i, j in zip(*np.where(np.triu(d < max(LONGEST.values()), 1)))
            if d[i, j] < LONGEST[''.join(sorted((names[i], names[j])))]}


def path(source, work, relax):
    work.mkdir(exist_ok=True, parents=True)
    names, ideal, fixed, idx, cell = slab(12, True)
    model = Relax(names, ideal, fixed, cell)
    swaps = [(idx[i, i%2, 0], idx[j, 0, 1], idx[i, 0, 1]) for i, j in ((5, 6), (4, 3))]
    previous = None
    for tag in tags(source):
        dest = work/f"p12-{tag}.npz"
        with np.load(source/f"p8-{tag}.npz") as record:
            trial = extend(record["x"])
        if dest.exists():
            with np.load(dest) as record:
                assert bool(record["relaxed"]) == relax
                x = record["x"]
        else:
            x = trial.copy() if previous is None or not relax else x + (trial - previous)
            if relax:
                edges = []
                if tag.startswith("foot"):
                    part, step = tag.split("-")
                    foot, old, new = swaps[int(part[-1])-1]
                    target = (int(step)-5)/10  # row_edge.scan, Å
                    edges = [(foot, old), (foot, new)]

                def bias(y, g):
                    extra = restraint(y, g, edges, target) if edges else 0.
                    print(tag, "trial", model.energy, abs(g[model.free]).max(), flush=True)
                    return extra

                energy = model.run(x, bias, tol=.004)
                residual = model.residual
            else:
                model.model.update(x / BOHR)
                model.result = model.model.singlepoint(model.result)
                energy = float(model.result.get("energy")) * HARTREE
                residual = abs(model.result.get("gradient")[model.free]).max() * HARTREE / BOHR
            contacts = [[norm(x[f]-x[k]) for k in (old,new)] for f,old,new in swaps]
            np.savez(dest, x=x, names=names, bonds=contacts, energy=energy, relaxed=relax,
                     periodic=True, load=0., residual=residual, fixed=sorted(fixed))
            print(tag, energy, residual, contacts, flush=True)
        previous = trial
    changed = network(names, x, cell) ^ network(names, ideal, cell)
    if changed:
        raise ValueError(f"Unexpected final contacts {changed}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--relax", action="store_true")
    path(**vars(parser.parse_args()))
