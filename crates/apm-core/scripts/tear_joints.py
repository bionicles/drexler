#!/usr/bin/env python3
"""How a joint between two equal blocks tears, at every size, with finite elements.

    uv run --python 3.11 --with numpy --with scipy tear_joints.py OUT.json

Two elastic blocks hold each other along one face. The faces pull with a force that rises, peaks and fades as they part
(Xu and Needleman, J. Mech. Phys. Solids 42 (1994) 1397). Only one number matters then: how long the joint is, in units of
modulus x energy / strength squared. Small joints let go all at once, and long ones open as a crack. Two ways to load them:

    lift    at one edge, where a lip of 5 % does not hold, as an arm opens a joint
    pull    straight, all over, while a spot of 10 % in the middle has not bonded, as in a car that brakes

The upper block is a mirror image of the lower one, so one of them is enough, and nothing drags along the joint. Joints that
are too long for the mesh to resolve where the faces let go follow the theory of cracks, from the same elements.
"""

import json
import sys

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.linalg import splu

TALL = 11.1 / 29.96  # Thickness of a block from a mill, in lengths.
POISSON = 0.1
ALONG, UP = 480, 26
LIP, SPOT = 0.05, 0.10
FRAMES = 16
# So much of the joint is torn. By then, the force has long passed its peak.
TORN = 0.8


def block():
    """Nodes and stiffness of a block one long, with a modulus of one, in plane strain. Its face is at the bottom."""
    x = np.linspace(0, 1, ALONG + 1)
    rise = np.geomspace(1, 24, UP)
    y = np.append(0, np.cumsum(rise)) * TALL / rise.sum()
    node = lambda i, j: j * (ALONG + 1) + i
    stiff = 1 / ((1 + POISSON) * (1 - 2 * POISSON)) * np.array(
        [[1 - POISSON, POISSON, 0], [POISSON, 1 - POISSON, 0], [0, 0, 0.5 - POISSON]])
    # Four corners, and shapes that bend without locking (Wilson's incompatible modes, condensed out).
    rows, cols, vals = [], [], []
    gauss = np.array([-1, 1]) / np.sqrt(3)
    wide = x[1]
    for j in range(UP):
        tall = y[j + 1] - y[j]
        k = np.zeros((12, 12))
        for a in gauss:
            for b in gauss:
                dx = np.array([-(1 - b), 1 - b, 1 + b, -(1 + b), -4 * a, 0]) / 2 / wide
                dy = np.array([-(1 - a), -(1 + a), 1 + a, 1 - a, 0, -4 * b]) / 2 / tall
                strain = np.zeros((3, 12))
                strain[0, 0::2], strain[1, 1::2] = dx, dy
                strain[2, 0::2], strain[2, 1::2] = dy, dx
                k += strain.T @ stiff @ strain * wide * tall / 4
        k = k[:8, :8] - k[:8, 8:] @ np.linalg.solve(k[8:, 8:], k[8:, :8])
        for i in range(ALONG):
            at = np.array([node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)])
            at = np.stack([2 * at, 2 * at + 1], 1).ravel()
            rows.append(np.repeat(at, 8)), cols.append(np.tile(at, 8)), vals.append(k.ravel())
    size = 2 * (ALONG + 1) * (UP + 1)
    return x, y, coo_matrix((np.concatenate(vals), (np.concatenate(rows), np.concatenate(cols))), (size, size)).tocsc()


class Joint:
    """What the face does under any forces on it: the block is solved once."""

    def __init__(self, load):
        self.x, self.y, k = block()
        n, top = ALONG + 1, UP * (ALONG + 1)
        self.share = np.gradient(self.x)
        self.share[[0, -1]] = 0.5 / ALONG
        size = k.shape[0]
        # A force of one: up along the left side, or evenly over the back.
        if load == "lift":
            part = np.gradient(self.y)
            part[[0, -1]] = np.diff(self.y)[[0, -1]] / 2
            self.grip, self.part = 2 * n * np.arange(UP + 1) + 1, part / part.sum()
            self.holds = self.x >= LIP
        else:
            self.grip, self.part = 2 * (top + np.arange(n)) + 1, self.share
            self.holds = np.abs(self.x - 0.5) >= SPOT / 2
        force = np.zeros(size)
        force[self.grip] = self.part
        # Three supports that carry nothing, for all forces together are in balance.
        held = np.array([2 * top, 2 * top + 1, 2 * (top + ALONG) + 1])
        free = np.setdiff1d(np.arange(size), held)
        solve = splu(k[free][:, free])
        right = np.zeros((size, n + 1))
        right[2 * np.arange(n) + 1, np.arange(n)] = 1
        right[:, n] = force
        moved = np.zeros((size, n + 1))
        moved[free] = solve.solve(right[free])
        self.moved = moved
        self.give, self.pushed = moved[1 : 2 * n : 2, :n], moved[1 : 2 * n : 2, n]
        self.lever = float(force[1::2] @ np.tile(self.x, UP + 1))
        # Lifting the block and tipping it.
        self.rigid = np.stack([np.ones(n), self.x], 1)

    def tear(self, ratio):
        """Pulls a joint so many crack lengths long until it is open. Force, in strength times area, and openings."""
        n = ALONG + 1
        hold = self.share * self.holds
        # Openings are in units of the one where the faces pull hardest. Both blocks give way.
        soft = 2 * np.e * ratio
        w, tilt, pull = np.zeros(n), np.zeros(2), 0.0
        path = [(0.0, w, tilt)]
        released = lambda w: 1 - (1 + w) * np.exp(-w)
        done, step = 0.0, 2e-3
        whole = hold.sum()
        while done < TORN * whole:
            goal = min(done + step * whole, TORN * whole)
            v, a, p = w.copy(), tilt.copy(), pull
            if len(path) == 1:
                # So little that it is still even.
                v = np.full(n, np.sqrt(2 * goal / whole))
                p = whole * np.e * v[0]
            else:
                before = path[-2]
                grow = step / last
                v, a, p = v + grow * (w - before[1]), a + grow * (tilt - before[2]), p + grow * (pull - before[0])
            for turn in range(30):
                fade = np.exp(1 - v)
                t, slope = v * fade, (1 - v) * fade
                wrong = np.concatenate([
                    v - soft * (self.pushed * p - self.give @ (hold * t)) - self.rigid @ a,
                    [hold @ t - p, (hold * self.x) @ t - self.lever * p, hold @ released(v) - goal]])
                if np.abs(wrong).max() < 1e-9 * max(1, np.abs(v).max()):
                    break
                m = np.zeros((n + 3, n + 3))
                m[:n, :n] = np.eye(n) + soft * self.give * (hold * slope)
                m[:n, n : n + 2], m[:n, n + 2] = -self.rigid, -soft * self.pushed
                m[n, :n], m[n + 1, :n] = hold * slope, hold * self.x * slope
                m[n, n + 2], m[n + 1, n + 2] = -1, -self.lever
                m[n + 2, :n] = hold * v * np.exp(-v)
                change = np.linalg.solve(m, -wrong)
                change *= min(1, 3 / max(np.abs(change[:n]).max(), 1e-9)) if turn > 3 else 1
                v, a, p = v + change[:n], a + change[n : n + 2], p + change[n + 2]
            else:
                step /= 2
                assert step > 1e-7, f"stuck at {done / whole:.3f} of {ratio}"
                continue
            w, tilt, pull, done, last = v, a, p, goal, step
            path.append((pull, w, tilt))
            step = min(step * 1.3, 0.02)
        return path

    def back(self, state, ratio):
        """How far the back of the block has moved, in units of openings: twice, as the face does."""
        pull, w, tilt = state
        n = ALONG + 1
        at = 2 * (UP * n + np.arange(0, n, ALONG // 32)) + 1
        t = self.share * self.holds * w * np.exp(1 - w)
        return 2 * np.e * ratio * (self.moved[at, n] * pull - self.moved[at, :n] @ t) + self.rigid[:: ALONG // 32] @ tilt

    def crack(self):
        """The largest force that a long joint bears, times the root of its length in crack lengths."""
        held, middle = np.flatnonzero(self.holds), ALONG / 2
        gone, moved = [], []
        for more in range(0, 160, 4):
            # From the lip onwards, or from the spot to both sides.
            shut = held[more:] if not self.holds[0] else held[np.abs(held - middle) >= SPOT * middle + more / 2]
            if len(shut) < 60:
                break
            m = np.zeros((len(shut) + 2,) * 2)
            m[:-2, :-2], m[:-2, -2:], m[-2:, :-2] = self.give[np.ix_(shut, shut)], -self.rigid[shut], self.rigid[shut].T
            t = np.linalg.solve(m, np.append(self.pushed[shut], [1, self.lever]))
            gone.append(-self.share[shut].sum())
            # How far a force of one moves what it acts on, in one block.
            tipped = t[-2] + t[-1] * np.tile(self.x, UP + 1)[self.grip // 2]
            here = self.moved[self.grip, -1] - self.moved[np.ix_(self.grip, shut)] @ t[:-2] + tipped
            moved.append(self.part @ here)
        # It gives up half of force times way for every bit that it grows, in both blocks.
        rate = np.gradient(moved, gone)
        return float(np.sqrt(1 / rate[1:-1]).max())


def short(values):
    """Three digits are plenty for a picture."""
    return [float(f"{v:.3g}") for v in values] if np.ndim(values) else float(f"{values:.3g}")


def main():
    out = {"tall": TALL, "loads": {}}
    ratios = np.geomspace(0.01, 100, 13)
    for load in ("lift", "pull"):
        joint = Joint(load)
        crack = joint.crack()
        peaks, films = [], []
        for index, ratio in enumerate(ratios):
            path = joint.tear(ratio)
            force = np.array([p for p, _, _ in path])
            peaks.append(float(force.max()))
            # Pictures at equal steps of what has let go, and the force in each: for every second size.
            pick = np.linspace(0, len(path) - 1, FRAMES).round().astype(int)
            if index % 2:
                continue
            films.append({"force": [short(force[i]) for i in pick],
                          "open": [short(path[i][1][:: ALONG // 32]) for i in pick],
                          "back": [short(joint.back(path[i], ratio)) for i in pick]})
            print(f"{load} {ratio:9.3g}  bears {peaks[-1]:.4f}  as a crack {crack / np.sqrt(ratio):.4f}  steps {len(path)}", flush=True)
        out["loads"][load] = {"crack": crack, "peaks": [round(p, 5) for p in peaks], "films": films}
    out["ratios"] = [float(f"{r:.6g}") for r in ratios]
    json.dump(out, open(sys.argv[1], "w"), separators=(",", ":"))


main()
