"""Check both lower bonds against piece size, periodic repeats and a downward load.

python row_edge.py OUT LENGTH [--periodic] [--load NN]
"""

import argparse
import json
from pathlib import Path

import numpy as np
from scipy.spatial.distance import pdist

from pictures import pictures
from row_shapes import NN, Relax, restraint
from two_rounds import ACROSS, ALONG, CH, LONGEST, Rounds, neighbours, norm, place, unit


def slab(length, periodic=False, gaps=(), covered=False, centre=5):
    """Taper the lower layers so that no two caps point at the same missing carbon.
    The middle pair has columns 4 and 5. Two chains repeat across a periodic cell.
    """
    if length < 8 or length % 2:
        raise ValueError("Need an even number of sites, at least eight")
    start = centre - length//2
    levels = {1: (-1, 0), 0: (-1, 0, 1), -1: (-1, 0, 1), -2: (0, 1), -3: (0,)}
    cell = None
    if periodic:
        levels = {layer: range(2) for layer in levels}
        # Vacuum separates slabs. tblite uses the zone centre only.
        cell = np.diag([length*ALONG/2, 2*ACROSS, 30.])

    def wrap(i, j, layer):
        return (start+(i-start)%length, j%2, layer) if periodic else (i, j, layer)

    sites = [(i, j, k) for k in levels for j in levels[k] for i in range(start, start+length) if (i,j,k) not in gaps]
    index = {s: i for i, s in enumerate(sites)}
    fixed = {i for s, i in index.items() if s[2] == min(levels)}
    x = [place(s) for s in sites]
    for s in sites:
        for o in neighbours(s):
            if wrap(*o) in index or (s[1:] == (0,1) and o[2] == 2) or (o in gaps and not covered):
                continue
            x.append(place(s) + CH * unit(place(o) - place(s)))
    if pdist(x).min() < CH-1e-6:
        raise ValueError("Overlapping caps")
    return ['C']*len(index) + ['H']*(len(x)-len(index)), np.array(x), fixed, index, cell


def from_film(turn):
    """Same piece, support and order of atoms as the movie, right after withdrawal."""
    frames = [atoms for t,_,_,atoms in pictures("whole_row") if t.startswith(f"{turn}-closing-")]
    names,x,fixed,idx,_ = slab(10,centre=3,gaps=Rounds.GAPS)
    for p in Rounds.ORDER[:turn]:
        for i in (1,0):
            idx[2*p+i,0,1]=len(names)
            names.append("C")
    def coords(atoms):
        assert [n for n,_ in atoms]==names
        return np.array([v[:3] for _,v in atoms])
    return names,coords(frames[0]),fixed,idx,None,coords(frames[-1])


def scan(out, length, periodic, load, turn=None, left_first=False):
    if turn:
        if periodic or length!=10:
            raise ValueError("The film uses ten sites with free ends")
        names,x,fixed,idx,cell,goal = from_film(turn)
        start=2*Rounds.ORDER[turn-1]
    else:
        names, x, fixed, idx, cell = slab(length, periodic)
        goal=x.copy()
        start=2*Rounds.ORDER[-1]
        # Seed the local opening. Each piece relaxes freely from here.
        atoms = next(a for w, _, _, a in pictures("whole_row") if w == "2-closing-rest")
        at = {int(v[3]): v[:3] for _, v in atoms}
        for i, atom in enumerate((82, 42, 41, 83), start-1):
            x[idx[i,0,1]] = at[atom]
    swaps = [(idx[i,i%2,0], idx[j,0,1], idx[i,0,1]) for i,j in ((start+1,start+2), (start,start-1))]
    if left_first:
        swaps.reverse()
    pair = [new for _,_,new in swaps]
    opt = Relax(names, x, fixed, cell)
    def network(y):
        delta = y[:,None]-y[None]
        if periodic:
            delta -= np.rint(delta/np.diag(cell))*np.diag(cell)
        dist = np.linalg.norm(delta,axis=-1)
        return {(i,j) for i,j in zip(*np.where(np.triu(dist<2.,1))) if dist[i,j]<LONGEST[names[i]+names[j]]}
    expected = network(goal)

    def point(tag, distances=(), target=0.):
        def bias(x,g):
            g[pair,2] += load/(len(pair)*NN)
            return load*x[pair,2].mean()/NN + (restraint(x,g,distances,target) if distances else 0.)

        key=(turn or 0, int(left_first))
        path = Path(f"{out}-{tag}.npz")
        if path.exists():
            with np.load(path) as record:
                if not np.array_equal(record.get("key",[0,0]),key) or float(record["load"]) != load or bool(record["periodic"]) != periodic or len(record["x"]) != len(x):
                    raise ValueError("Choose a new output prefix")
                x[:] = record["x"]
                return float(record["potential"])
        energy = opt.run(x, bias, tol=.004)
        potential = energy + load*x[pair,2].mean()/NN
        bonds = [[norm(x[f]-x[k]) for k in (old,new)] for f,old,new in swaps]
        np.savez(path, x=x,key=key, names=names, bonds=bonds, potential=potential, energy=energy, load=load,
                 periodic=periodic, residual=opt.residual, fixed=sorted(fixed))
        print(json.dumps(dict(tag=tag, n=len(x), bonds=bonds, potential=potential, residual=opt.residual)), flush=True)
        return potential

    base = point("open")
    for n,(foot,old,new) in enumerate(swaps,1):
        if norm(x[foot]-x[new]) < LONGEST['CC']:
            print("Already closed", n, flush=True)
            continue
        distances = [(foot,old),(foot,new)]
        targets = np.arange(-.5,.51,.1)
        energies = []
        for j,target in enumerate(targets):
            energies.append(point(f"foot{n}-{j}", distances, target))
            if norm(x[foot]-x[new]) < 1.7:
                break
        end = point(f"free{n}")
        print("sampled rise",n,max(energies+[base,end])-base, "change",end-base,flush=True)
        if norm(x[foot]-x[new]) >= LONGEST['CC']:
            raise RuntimeError(f"Foot {foot} still open")
        base = end
    if load:
        load=0.
        point("unloaded")
    if network(x) != expected:
        raise RuntimeError(f"Unexpected final bonds {network(x)^expected}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out")
    parser.add_argument("length", type=int)
    parser.add_argument("--periodic", action="store_true")
    parser.add_argument("--load", type=float, default=0.)
    parser.add_argument("--turn", type=int, choices=(1,2))
    parser.add_argument("--left-first", action="store_true")
    scan(**vars(parser.parse_args()))
