"""Force model for the roller and isolated takers in close_row.py.

Pocket dimensions, stiffness and approach distances are design inputs in Å
and eV/Å², shared with the two_rounds.xyz model in the chemistry study.
"""
import numpy as np

from learned import Learned
from row_shapes import NN
from two_rounds import Rounds, norm, towards, unit


PLAY, STIFF = 0.3, 4.0


class Loader:
    TOOL, GE = Rounds.TOOL, (0, 1)

    def far(self, i, j):
        return norm(self.x[i]-self.x[j])

    def up(self):
        middle = self.x[[0, 1]].mean(0)
        cage = self.x[2:37]
        return unit(cage[np.linalg.norm(cage - middle, axis=1) < 4].mean(0) - middle)

    def settle(self, atoms, held, spins, wall=None, steps=160, small=.04):
        names = [self.names[i] for i in atoms]
        free = np.array([i not in held for i in atoms])
        thick = np.array([1.6, 1.6, 1.0, 1.0])

        def pressed(x):
            floor, way = wall
            away = x[:, -4:] - floor
            high = away @ way
            aside = away - high[..., None] * way
            far = np.linalg.norm(aside, axis=-1, keepdims=True)
            rim = np.maximum(0, far - PLAY) / np.maximum(far, 1e-9)
            return STIFF * (np.maximum(0, thick - high)[..., None] * way - rim * aside)

        def push(x, _):
            force = -likely.energies(x)[1]
            if wall:
                force[:, -4:] += pressed(x)
            return np.where(free[None, :, None], force, 0), {}

        x = self.x[atoms][None].copy()
        # At most two spin choices, as in the isolated tool model.
        fits = sorted(spins, key=lambda n: Learned(names, n).energies(x)[0][0])
        likely = Learned(names, fits)
        x, _, worst = self.relax(x, push, free, steps, small)
        self.x[atoms] = x[0]
        return likely.energy(x[0])[0], norm(pressed(x).sum(1)) if wall else 0., worst

    def load(self, turn, offset=None):
        """The roller presses the molecule on, until both of its carbons are on the tool, and goes back."""
        gas = list(self.gas[turn])
        up, middle = self.up(), self.x[[0, 1]].mean(0)
        along = self.x[1] - self.x[0]
        along = unit(along - (along @ up) * up)
        lies = middle + np.outer([-0.605, 0.605, -1.675, 1.675], along)
        self.x[gas] = lies - 3.6 * up
        atoms = [*self.TOOL, *gas]
        contacts = lambda: [round(self.far(c, g), 2) for c in gas[:2] for g in self.GE]
        hardest = 0.0
        for deep in np.arange(-5.2, -2.9, 0.15):
            floor = lies + deep * up
            if offset:
                floor += offset(deep) * np.cross(up, along)
            energy, bears, worst = self.settle(atoms, self.top, [0, 2], wall=(floor, up))
            hardest = max(hardest, NN * bears)
            self.note(f"{turn + 1} loading roller {deep:.2f}", atoms, energy, worst, nN=round(NN * bears, 2), CGe=contacts(), GeGe=round(self.far(0, 1), 2))
            if sum(self.far(c, g) < 2.2 for c in gas[:2] for g in self.GE) >= 2:
                break
        energy, _, worst = self.settle(atoms, self.top, [0, 2], steps=400)
        self.note(f"{turn + 1} loaded", atoms, energy, worst, hardest=round(hardest, 2), CGe=contacts(), GeGe=round(self.far(0, 1), 2))

    def take(self, turn, second):
        """A taker comes for one of the two hydrogens, and leaves with it."""
        gas, number = self.gas[turn], 2 * turn + second
        carbon, hydrogen = gas[second], gas[2 + second]
        rest = [*self.TOOL, *gas[:2], *([] if second else [gas[3]])]
        taker = list(self.takers[number])
        bond, up = unit(self.x[hydrogen] - self.x[carbon]), self.up()
        axis = unit(self.x[taker[0]] - self.x[taker[2]])
        # Where its end would be 1.5 Å from the hydrogen, and then further down.
        there = self.x[hydrogen] + 1.5 * bond
        self.x[taker] = (self.x[taker] - self.x[taker[0]]) @ towards(axis, -bond) + there - 2.0 * up
        atoms, hand = [*rest, hydrogen, *taker], taker[2:]
        held, spins, word = {*self.top, *hand}, [0, 2] if second else [1], f"{turn + 1} taker {second + 1}"

        def look(title):
            energy, _, worst = self.settle(atoms, held, spins)
            self.note(f"{word} {title}", atoms, energy, worst, CH=round(self.far(carbon, hydrogen), 2), HT=round(self.far(hydrogen, taker[0]), 2))

        came = 0.0
        tilt = round(float(np.degrees(np.arccos(-bond @ up))), 1)
        print(word, "taker tilted by", tilt, flush=True)
        look("0.0")
        while self.far(hydrogen, taker[0]) > self.far(carbon, hydrogen) - 0.2 and came < 2.6:
            by = 0.3 if self.far(hydrogen, taker[0]) > 2.1 else 0.1
            came += by
            self.x[hand] += up * by
            look(f"{came:.1f}")
        for back in (0.5, 0.5, 1.0, 1.0, 1.5):
            self.x[hand] -= up * back
            look("leaves")
        if self.far(carbon, hydrogen) < 2:
            raise SystemExit(f"{word}: it has not got its hydrogen")
        self.settle([hydrogen, *taker], hand, [0], steps=300)
        energy, _, worst = self.settle(rest, self.top, [0, 2] if second else [1], steps=400)
        self.note(f"{word} gone", rest, energy, worst, CGe=[round(self.far(c, g), 2) for c in gas[:2] for g in self.GE], GeGe=round(self.far(0, 1), 2))
