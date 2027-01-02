"""Clear a repeating groove. Put down two pairs, then fill the gap between them.

Set SOCKET to the OrbMol service. Run close_row.py WORK.
"""
import argparse
from pathlib import Path

import numpy as np
from scipy.optimize import BFGS
from scipy.spatial.transform import Rotation
from tblite.exceptions import TBLiteRuntimeError

from close_path import network
from fast_quantum import BOHR, HARTREE
from one_row import ROW, UP, Row
from row_edge import slab
from row_shapes import NN, Relax, coordinates
from two_rounds import LONGEST, frame, neighbours, norm, place, towards, unit


def relax_tool(x, push, free, steps, small):
    """Minimize from the actual coordinates. Only the handle is fixed.

    The solver uses forces because the isolated tool's reported energy is rounded.
    SciPy BFGS, https://docs.scipy.org/doc/scipy/reference/generated/scipy.optimize.BFGS.html
    """
    scale = coordinates(x[0], free)
    inverse = BFGS(init_scale=1.)
    inverse.initialize(scale.shape[0], 'inv_hess')
    previous = None
    worst = np.inf
    for n in range(steps):
        force, _ = push(x, worst)
        worst = float(np.linalg.norm(force[0, free], axis=1).max())
        if worst < small:
            return x, n, worst
        gradient = -force[0, free].ravel() @ scale
        if previous is not None:
            inverse.update(step, gradient - previous)
        step = -inverse.dot(gradient)
        # Limit the length of a numerical step without imposing a direction.
        move = (scale @ step).reshape(-1, 3)
        step *= min(1., .10 / np.linalg.norm(move, axis=1).max())
        x[0, free] += (scale @ step).reshape(-1, 3)
        previous = gradient
    raise RuntimeError(f"Unsettled tool, worst force {worst:.3f} eV/Å")


def prepare(job, turn):
    """Reload from the returned tool, without a surface in the learned calculation."""
    from close_load import Loader
    from learned import fall
    from pictures import pictures

    class Isolated(Loader):
        def relax(self, x, push, free, steps, small):
            # Match the solvers of the recording on either side of the restart.
            if turn == 0 or (turn == 1 and self.count <= 23):
                return fall(x, push, steps, small, stride=.04)
            return relax_tool(x, push, free, steps, small)

        def settle(self, atoms, held, spins, **options):
            assert not set(atoms).intersection(job.piece)
            k = self.count
            self.count += 1
            path = job.out/f"load-{turn}-{k}.npz"
            start = self.x[atoms].copy()
            if path.exists():
                with np.load(path) as record:
                    assert np.array_equal(atoms, record['ids'])
                    np.testing.assert_allclose(start, record['start'], atol=1e-8)
                    self.x[atoms] = record['x']
                    return tuple(record['result'])
            result = super().settle(atoms, held, spins, **options)
            np.savez(path, start=start, ids=atoms, x=self.x[atoms], result=result)
            return result

        def note(self, title, atoms, energy, worst, **more):
            job.snapshot(title.replace(' ', '-'), list(atoms))
            print(title, energy, worst, more, flush=True)

    loader = Isolated()
    loader.count = 0
    loader.names, loader.x, loader.top = job.names, job.x, job.top
    loader.gas = [list(range(i, i+4)) for i in range(37, 37+4*len(job.order), 4)]
    first = loader.gas[-1][-1]+1
    loader.takers = [list(range(i, i+6)) for i in range(first, first+12*len(job.order), 6)]
    hand = next(atoms for _, _, _, atoms in pictures('first_hydrogen'))[41:]
    for number in (2*turn, 2*turn+1):
        job.x[loader.takers[number]] = [p for _,p in hand]
    # Trial roller offset in Å. At -4 Å the third molecule drifts 0.056 Å across
    # the pocket. Move the roller toward the germanium on its next step.
    loader.load(turn, lambda z: .05 if turn >= 2 and z > -3.99 else 0.)
    pair = loader.gas[turn][:2]
    if any(min(job.d(c, g) for g in loader.GE) >= LONGEST['CGe'] for c in pair):
        raise RuntimeError("Roller failed to load the pair")
    for side in (0, 1):
        loader.take(turn, side)
        owner = loader.takers[2*turn+side][0]
        if job.d(owner, loader.gas[turn][side+2]) >= LONGEST['CH']:
            raise RuntimeError("Taker lost its hydrogen")
    return pair


class SlabRelax(Relax):
    damping = .4

    def run(self, x, bias=None, tol=.01):
        # At a transfer the electron density can oscillate between partners.
        # Start the electronic solver afresh at the same geometry with more damping.
        for damping in (self.damping, .15, .05):
            self.model.set("mixer-damping", damping)
            self.model.set("mixer-memory", 20)
            try:
                return super().run(x, bias, tol)
            except TBLiteRuntimeError as err:
                if "SCF not converged" not in str(err) or damping == .05:
                    raise
                print(err, "at damping", damping, flush=True)
                self.result = None


class Periodic(Row):
    load = prepare
    # Site zero of the groove starts at column -2. Keep the last two sites bare.
    ORDER = (-1, 1, 0, 2, 3)

    def grow(self):
        self.snapshot("begin", self.TOOL)
        self.snapshot("groove", self.piece, self.fixed)
        self.clear()
        for turn in range(3):
            self.land(turn)

    def __init__(self, out):
        super().__init__(out)
        start = min(self.piece)
        names, x, held, sites, self.cell = slab(len(ROW), True, ROW, True, centre=3)
        self.x, self.names = self.x[:start], self.names[:start]
        self.piece = self.add(names, x)
        self.site = {s: start+i for s, i in sites.items()}
        self.fixed = {start+i for i in held}
        self.parents = {i: min(self.site.values(), key=lambda c: self.d(i,c))
                        for i in self.piece if self.names[i] == 'H'}

    def d(self, i, j):
        if not hasattr(self, 'cell'):
            return super().d(i, j)
        delta = self.x[i] - self.x[j]
        return norm(delta - self.cell @ np.rint(delta/self.cell.diagonal()))

    def snapshot(self, title, ids, fixed=None, scan=None):
        assert scan is None
        active = fixed is not None and self.fixed.issubset(fixed)
        group = tuple(ids), frozenset(fixed or ())
        k = self.step
        new = not (self.out/f"{k:04d}.npz").exists()
        if new and active and group != self.group:
            self.model = SlabRelax([self.names[i] for i in ids], self.x[ids],
                               {j for j,i in enumerate(ids) if i in fixed}, self.cell)
            self.group = group
        super().snapshot(title, ids, fixed)
        if new and active and "-landing-" in title:
            # dE/dx on fixed handle atoms is the external force. Integrate along the grip.
            gradient = self.model.result.get("gradient") * HARTREE / BOHR
            force = gradient[[ids.index(i) for i in self.top]] * NN
            pos = self.x[self.top]
            prev = self.out/f"hand-{k-1}.npz"
            work = 0.
            if prev.exists():
                with np.load(prev) as p:
                    work = np.sum((force+p['force'])*(pos-p['pos']))/(2*NN)
            np.savez(self.out/f"hand-{k}.npz", force=force, pos=pos, work=work)
            print(title, "external nN", force.sum(0), "work eV", work, flush=True)

    def close(self, turn, c, foot, neighbour):
        raise RuntimeError(f"Open foot {foot}-{c} at {self.d(foot,c):.4f} Å")

    offset = (-.7,.4)
    tilt = 12.

    def grip(self, turn, z, pose):
        if turn != 2 or z >= 2:
            return pose
        centre = (place((0,0,1))+place((1,0,1)))/2 + z*UP
        fraction = min(1., (2.-z)/.6)
        rotation = Rotation.from_rotvec(np.radians(fraction*self.tilt)*unit(np.array([1.,-1.,0.])))
        return centre + rotation.apply(pose-centre) + fraction*np.array([*self.offset,0.])

    def lift(self, turn, z, right):
        # In the gap the neighbours can hold the pair during release.
        if turn == 2:
            return max(right[2:]) < LONGEST["CC"] and min(right[:2]) < 1.65
        return super().lift(turn, z, right)

    def press(self, turn):
        if turn < 2:
            yield from super().press(turn)
            return
        # Trial grip offsets in Å after reaching 2 Å. The hanging pair is
        # displaced toward the right neighbour and the near side of the groove.
        for z in (3., 2., 1.8, 1.6, 1.4, 1.3, 1.15, .95, .8):
            yield z, 0., 0.
            with np.load(self.out/f"hand-{self.step-1}.npz") as h:
                if norm(h["force"].sum(0)) > 3:
                    raise RuntimeError("Press exceeds 3 nN")
        raise RuntimeError("Open at end of press")

    def land(self, turn):
        super().land(turn)
        for i in (-2, 7):
            if (i, 0, 1) in self.site:
                self.site[i + (len(ROW) if i < 0 else -len(ROW)), 0, 1] = self.site[i, 0, 1]
        for s in ROW.intersection(self.site):
            i = s[0]
            if self.d(self.site[s], self.site[i,i%2,0]) >= 1.65:
                raise RuntimeError(f"Long lower contact at {s}")

    def cover(self):
        # Every atom in this repeat has two row neighbours. No end caps.
        names, x = frame("onto_diamond", "gives")
        ids = [65,61,62,63,64,*range(66,72)]
        giver = x[ids]-x[65]
        order = [s for p in reversed(self.order) for s in sorted(ROW) if s[0]//2 == p]
        for n, s in enumerate(order, 1):
            c = self.site[s]
            above = next(o for o in neighbours(s) if o[2] == 2)
            direction = unit(place(above)-place(s))
            axis = giver @ towards(unit(giver[1]), direction)

            def clearance(y):
                gap = y[1:,None]-self.x[self.piece]
                gap -= np.rint(gap/self.cell.diagonal())*self.cell.diagonal()
                return np.linalg.norm(gap,axis=-1).min()

            poses = (Rotation.from_rotvec(a*direction).apply(axis)+self.x[c]+1.9*direction
                     for a in np.arange(0, 2*np.pi, .1))
            arm = self.add([names[i] for i in ids], max(poses, key=clearance)+1.8*UP)
            self.transfer(f"covering-{n}",arm,arm[3:8],arm[0],arm[1],c,np.arange(0,-3.1,-.25))
            self.piece.append(arm[0])
            self.parents[arm[0]] = c
        self.snapshot("covered", self.piece, self.fixed)
        expected = {tuple(sorted((h,c))) for h,c in self.parents.items()}
        for s,c in self.site.items():
            for i,j,l in neighbours(s):
                other = self.site.get(((i+2)%len(ROW)-2, j%2, l))
                if other is not None:
                    expected.add(tuple(sorted((c,other))))
        actual = network([self.names[i] for i in self.piece], self.x[self.piece], self.cell)
        diff = expected ^ {tuple(sorted((self.piece[a],self.piece[b]))) for a,b in actual}
        if diff:
            raise RuntimeError(f"Unexpected final contacts {diff}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('work', type=Path)
    parser.add_argument('--offset', type=float, nargs=2, default=Periodic.offset)
    parser.add_argument('--tilt', type=float, default=Periodic.tilt)
    args = parser.parse_args()
    job = Periodic(args.work)
    job.offset = args.offset
    job.tilt = args.tilt
    try:
        job.grow()
    finally:
        job.export()
