"""Check the press. python close_stroke.py ROW TURN [--shift DX DY DZ] [--angle DEG]

On turns 1 and 2 test an earlier lift. On turn 3 perturb the transfer and
withdrawal from the last pre-contact frame. Distances in Å, work in eV.
"""
import argparse
from pathlib import Path

import numpy as np

from close_path import network
from close_row import Periodic, SlabRelax
from fast_quantum import BOHR, HARTREE
from one_row import ROW, Row
from row_edge import slab
from row_shapes import NN
from two_rounds import LONGEST, norm


def stroke(row, turn, shift, angle, stop=None, film=None, damping=SlabRelax.damping):
    height = 1.3 if turn == 3 else 2.
    trial = Periodic(row)
    trial.tilt += angle
    # Full slab geometry and site numbers are the same as in close_row.Periodic.
    for path in sorted(row.glob('[0-9][0-9][0-9][0-9].npz')):
        with np.load(path) as a:
            if str(a['title']) == 'groove':
                offset = int(a['ids'][0])
            if str(a['title']) == f'{turn}-landing-at-{height:.2f}':
                x, names, ids, fixed = a['x'], list(a['names']), list(a['ids']), set(a['fixed'])
                break
    else:
        raise ValueError('No approach saved')
    _, _, _, sites, cell = slab(len(ROW), True, ROW, True, centre=3)
    grip = [ids.index(i) for i in sorted(fixed.intersection(Row.TOOL))]
    held = {ids.index(i) for i in fixed}
    pair = [ids.index(37+4*(turn-1)+k) for k in (0,1)]
    columns = [2*trial.ORDER[turn-1]+i for i in (1,0)]
    feet = [ids.index(offset+sites[i,i%2,0]) for i in columns]
    tip = x[grip].copy()
    opt = SlabRelax(names, x, held, cell)
    opt.damping = damping
    with np.load(row/f"hand-{int(path.stem)}.npz") as a:
        force = a['force']
    if turn == 3:
        with np.load(row/'0212.npz') as a:
            tip = a['x'][grip]
    out = row.parent/('stroke-' + str(turn) + '-' + '_'.join(map(str, [*shift,angle])))
    if stop is not None:
        out = out.with_name(out.name+f'-direct-{stop}')
    if damping != SlabRelax.damping:
        out = out.with_name(out.name+f'-mix-{damping}')
    out.mkdir(exist_ok=True)
    work = 0.
    frames = []

    def step(z, direction):
        nonlocal x, force, work
        pose = trial.grip(turn-1, z, tip + [0, 0, z-2]) + shift
        delta = pose - x[grip]
        key = out/f'{direction}-{z:.2f}.npz'
        old = force
        if key.exists():
            with np.load(key) as a:
                np.testing.assert_allclose(x, a['start'], atol=1e-9)
                x, force = a['x'], a['force']
                np.testing.assert_allclose(x[grip], pose, atol=1e-9)
        else:
            start = x.copy()
            x[grip] = pose
            energy = opt.run(x)
            force = opt.result.get('gradient')[grip] * HARTREE / BOHR * NN
            np.savez(key, x=x, start=start, names=names, ids=ids, force=force,
                     energy=energy, residual=opt.residual, fixed=sorted(fixed))
        work += np.sum(delta*(force+old))/(2*NN)
        lower = np.linalg.norm(x[pair]-x[feet], axis=1)
        ge = min(norm(x[c]-x[g]) for c in pair for g in (0,1))
        net = norm(force.sum(0))
        frames.append((key,net,work))
        print(direction, z, 'feet', lower, 'Ge', ge, 'nN', net, 'work', work, flush=True)
        if net > 3:
            raise RuntimeError("Force exceeds 3 nN")
        return max(lower) < 1.65 and ge > LONGEST['CGe']

    if turn == 3:
        step(1.15, 'at')
        # Follow a late closure until the tool is clear. Check a free rest
        # only when the tool has no remaining contact with the surface.
        if not any(step(z, 'up') for z in (1.45, 1.75, 2.15, 2.65, 3.25, 4.05)):
            at = [j for j,i in enumerate(ids) if i not in trial.TOOL]
            if any((i in at) != (j in at) for i,j in network(names,x,cell)):
                raise RuntimeError('Tool retains contact with the pair or slab')
            key = out/'free.npz'
            if not key.exists():
                free = x[at]
                slab_names = [names[i] for i in at]
                bottom = {j for j,i in enumerate(at) if i in held}
                model = SlabRelax(slab_names,free,bottom,cell)
                energy = model.run(free, tol=.001)
                np.savez(key,x=free,start=x[at],ids=np.array(ids)[at],names=slab_names,
                         energy=energy,residual=model.residual)
            with np.load(key) as rest:
                np.testing.assert_allclose(x[at],rest['start'],atol=1e-9)
                x[at] = rest['x']
            lower = np.linalg.norm(x[pair]-x[feet], axis=1)
            print('tool away, feet',lower,flush=True)
            if max(lower) >= 1.65:
                raise RuntimeError('Open at rest')
    else:
        if stop is not None:
            step(stop, 'at')
        elif not any(step(z, 'at') for z in (1.6, 1.5, 1.4, 1.3)):
            raise RuntimeError('Pair did not release with both feet closed')
        for z in (1.9, 2.8, 3.55, 4.3):
            if not step(z, 'up'):
                raise RuntimeError('Lost a lower bond during withdrawal')
    # Check every contact against the accepted final withdrawal, including the cage.
    for other in sorted(row.glob('[0-9][0-9][0-9][0-9].npz'), reverse=True):
        with np.load(other) as a:
            if str(a['title']).startswith(f'{turn}-landing-up-'):
                assert ids == list(a['ids'])
                changed = network(names, x, cell) ^ network(names, a['x'], cell)
                if changed:
                    raise RuntimeError(f"Changed contacts {changed}")
                if film:
                    with film.open('w') as f:
                        for k,(key,net,net_work) in enumerate(frames):
                            with np.load(key) as frame:
                                print(len(ids),file=f)
                                print(f'{turn}-landing-{key.stem} {k} nN={net} work={net_work}',file=f)
                                for i,symbol,r in zip(ids,names,frame['x']):
                                    print("%-2s %9.4f %9.4f %9.4f %4d" % (symbol,*r,i),file=f)
                return
    raise ValueError('No reference withdrawal')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('row', type=Path)
    parser.add_argument('turn', type=int)
    parser.add_argument('--shift', nargs=3, type=float, default=[0., 0., 0.])
    parser.add_argument('--angle', type=float, default=0.)
    parser.add_argument('--damping', type=float, default=SlabRelax.damping)
    parser.add_argument('--stop', type=float, help="Direct press to this height on an isolated site")
    parser.add_argument('--film', type=Path, help="Save a successful isolated-site withdrawal")
    stroke(**vars(parser.parse_args()))
