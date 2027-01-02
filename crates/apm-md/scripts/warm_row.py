"""Lay one pair of carbon atoms with heat, along a chosen way, many times at once.

The slab, the tool and the pair are those of close_row.xyz at its third landing.
All atoms move but the lowest carbons. Springs, together as stiff as the tool on
its drum, pull the handle along the way. Forces come from a learned model for
crystals (orb-v3-conservative-20-omat, trained on PBE), steps last 1 fs, and
hydrogen weighs three times as much. The tool moves millions of times faster
than in a mill, so this shows where atoms go, not how often a real tool fails.

    warm_row.py OUT.npz --way=-0.3,0,0 --way=-0.3,0,10 --open left

A way is ALONG,ACROSS,TILT[,FROM,FULL[,TURN]], in ångströms and degrees. With FROM
and FULL, shift and tilt grow evenly between these two heights. Needs orb-models
and a graphics card. Judge the result with warm_judge.py.
"""
import argparse
from pathlib import Path

import numpy as np
import torch
from ase import Atoms
from orb_models.forcefield import atomic_system, base, pretrained
from scipy.spatial.transform import Rotation

from two_rounds import place

CELL = np.array([5 * 3.567 / 2**.5, 2 * 3.567, 30.])
HANDLE = (6, 12, 15, 23, 24, 29, 30, 34)
STILL = range(187, 207)
PAIR = (45, 46)
# The pair on each side and the feet it stands on.
SIDES = {'left': {37: 138, 38: 127}, 'right': {41: 142, 42: 131}}
TOP, LIFTED = 3., 3.6  # Å above the place where the pair belongs
STIFF = 1000. / 16.02176634  # N/m in eV/Å²
BOLTZMANN = 8.617333e-5  # eV/K
ACCELERATION = 9.648533e-3  # eV/(Å·u) in Å/fs²
WEIGHT = {'C': 12.011, 'H': 3.024, 'Ge': 72.63}
UP = np.array([0., 0., 1.])


def start(recording):
    """Elements, positions and numbers of the atoms as the tool comes down for the third time."""
    lines = recording.read_text().splitlines()
    at = 0
    while not lines[at + 1].startswith('3-landing'):
        at += int(lines[at]) + 2
    rows = [line.split() for line in lines[at + 2:at + 2 + int(lines[at])]]
    return [r[0] for r in rows], np.array([r[1:4] for r in rows], float), [int(r[4]) for r in rows]


def prepare(names, x, ids, side, covered):
    """Take the pair on one side away. Leave its feet bare, or put a hydrogen on each."""
    for atom, foot in SIDES.get(side, {}).items():
        k = ids.index(atom)
        if covered:
            bond = x[k] - x[ids.index(foot)]
            bond -= np.round(bond / CELL) * CELL
            names[k], x[k] = 'H', x[ids.index(foot)] + 1.1 * bond / np.linalg.norm(bond)
        else:
            names.pop(k), ids.pop(k)
            x = np.delete(x, k, 0)
    return names, x, ids


def pose(x, height, way):
    """Where atoms that move with the tool are when it is at this height on its way."""
    along, across, tilt, *more = way
    begins, full, turn = (more + [99., 98., 0.][len(more):])
    share = np.clip((begins - height) / (begins - full), 0, 1)
    centre = (place((0, 0, 1)) + place((1, 0, 1))) / 2 + height * UP
    lean = Rotation.from_rotvec(np.radians(share * tilt) * np.array([1, -1, 0]) / 2**.5)
    spin = Rotation.from_rotvec(np.radians(turn) * UP)
    return centre + (lean * spin).apply(x + (height - TOP) * UP - centre) + share * np.array([along, across, 0.])


class Model:
    def __init__(self, names):
        self.names = names
        self.net = pretrained.orb_v3_conservative_20_omat(device='cuda', precision='float32-high')

    def __call__(self, x):
        graphs = [atomic_system.ase_atoms_to_atom_graphs(
            Atoms(self.names, one, cell=CELL, pbc=True, info=dict(charge=0, spin=1)),
            system_config=self.net.system_config, device='cuda') for one in x]
        forces = self.net.predict(base.batch_graphs(graphs))['grad_forces']
        return forces.detach().double().cpu().numpy().reshape(x.shape)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('out', type=Path)
    p.add_argument('--way', action='append', required=True, type=lambda s: [float(v) for v in s.split(',')])
    p.add_argument('--open', choices=SIDES, help='the side without a neighbour')
    p.add_argument('--covered', action='store_true', help='hydrogen on the next place')
    p.add_argument('--kelvin', type=float, default=348.)
    p.add_argument('--speed', type=float, default=150., help='m/s on the way down, twice that on the way up')
    p.add_argument('--low', type=float, default=1., help='lowest point, Å')
    p.add_argument('--seed', type=int, default=0)
    p.add_argument('--steps', type=int, help='stop early, to try it out')
    a = p.parse_args()

    names, x0, ids = prepare(*start(Path(__file__).parents[1] / 'data/close_row.xyz'), a.open, a.covered)
    handle = [ids.index(i) for i in HANDLE]
    still = [ids.index(i) for i in STILL]
    rides = [k for k, i in enumerate(ids) if i <= 36 or i in PAIR]
    deep = [k for k, i in enumerate(ids) if i >= 117 and x0[k, 2] < x0[still, 2].min() + 2.3]
    x = np.repeat(x0[None], len(a.way), 0)
    for copy, way in zip(x, a.way):
        copy[rides] = pose(x0[rides], TOP, way)
    mass = np.array([WEIGHT[n] for n in names])[None, :, None]
    heat = np.sqrt(BOLTZMANN * a.kelvin * ACCELERATION / mass)
    dice = np.random.default_rng(a.seed)
    v = dice.normal(size=x.shape) * heat
    down = int((TOP - a.low) / (a.speed * 1e-5))
    up = int((LIFTED - a.low) / (2 * a.speed * 1e-5))
    heights = np.concatenate([np.full(300, TOP), np.linspace(TOP, a.low, down), np.full(300, a.low),
                              np.linspace(a.low, LIFTED, up), np.full(300, LIFTED)])[:a.steps]
    model = Model(names)
    bare, pictures, pulls = model(x), [], []
    for n, height in enumerate(heights):
        # Langevin: all atoms while it settles, then only the handle and the deep layers.
        rub = np.zeros_like(mass)
        rub[:, deep + handle] = 1e-3
        if n < 300:
            rub[:] = 1e-2
        keep = np.exp(-rub)
        goal = np.array([pose(x0[handle], height, way) for way in a.way])

        def total():
            pull = -STIFF / len(handle) * (x[:, handle] - goal)
            force = bare.copy()
            force[:, handle] += pull
            force[:, still] = 0
            return force, pull.sum(1)

        v += .5 * ACCELERATION * total()[0] / mass
        v[:, still] = 0
        x += .5 * v
        v = keep * v + np.sqrt(1 - keep**2) * heat * dice.normal(size=x.shape)
        v[:, still] = 0
        x += .5 * v
        bare = model(x)
        force, pull = total()
        v += .5 * ACCELERATION * force / mass
        pulls.append(np.linalg.norm(pull, axis=1) * 1.602176634)
        if n % 25 == 24:
            pictures.append(x.astype('f4'))
    np.savez_compressed(a.out, x=np.array(pictures), ids=ids, names=names, pull=np.array(pulls), ways=[str(w) for w in a.way])


if __name__ == '__main__':
    main()
