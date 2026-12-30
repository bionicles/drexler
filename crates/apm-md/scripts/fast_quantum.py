"""Structures in fast quantum mechanics (GFN2-xTB with tblite): energies, and relaxing them. For the other scripts."""

import json
import sys

import numpy as np
from tblite.interface import Calculator

HARTREE, BOHR = 27.211386, 0.529177
NUMBER = {"H": 1, "C": 6, "Si": 14, "Ge": 32}


class Atoms:
    """A structure: atoms, places, which of them are fixed, and how many electrons are unpaired."""

    def __init__(self, atoms, x, held, unpaired):
        self.names, self.x, self.held = list(atoms), np.array(x, float), np.array(held, bool)
        numbers = np.array([NUMBER[a] for a in self.names])
        assert (numbers.sum() - unpaired) % 2 == 0
        self.method = Calculator("GFN2-xTB", numbers, self.x / BOHR, uhf=unpaired)
        self.method.set("verbosity", 0)
        self.method.set("temperature", 1500 * 3.166808e-6)
        self.method.set("max-iter", 400)

    def energy(self):
        self.method.update(self.x / BOHR)
        r = self.method.singlepoint()
        return float(r.get("energy")) * HARTREE, r.get("gradient") * HARTREE / BOHR

    def relax(self, spring=None, steps=600, small=0.03):
        """Relaxes; a spring, or each of several, draws two groups of atoms to a distance. Returns the energy without them."""
        springs = [spring] if isinstance(spring, tuple) else spring or []
        v, dt, mix, good = np.zeros_like(self.x), 0.1, 0.1, 0
        for n in range(steps):
            e, slope = self.energy()
            slope = slope.copy()
            for a, b, goal in springs:
                d = self.x[a].mean(axis=0) - self.x[b].mean(axis=0)
                far = np.linalg.norm(d)
                pull = 40.0 * (far - goal) * d / far
                slope[a] += pull / len(a)
                slope[b] -= pull / len(b)
            f = np.where(self.held[:, None], 0.0, -slope)
            worst = np.linalg.norm(f, axis=1).max()
            if worst < small:
                break
            if (f * v).sum() > 0:
                v = (1 - mix) * v + mix * f * np.linalg.norm(v) / np.linalg.norm(f)
                good += 1
                if good > 4:
                    dt, mix = min(1.15 * dt, 0.35), 0.99 * mix
            else:
                v, dt, mix, good = np.zeros_like(self.x), 0.5 * dt, 0.1, 0
            v = v + dt * f
            move = dt * v
            self.x = self.x + move * min(1.0, 0.12 / max(np.linalg.norm(move, axis=1).max(), 1e-9))
        else:
            # Atoms have moved since the last look.
            e, _ = self.energy()
            print(f"not at rest after {steps} steps: up to {worst:.2f} eV/\u00c5", file=sys.stderr)
        return e

    def write(self, path, tag):
        with open(path, "a") as file:
            print(len(self.names), f"\n{tag}", file=file)
            for s, q in zip(self.names, self.x):
                print(s, *np.round(q, 4), file=file)

    def distance(self, i, j):
        return round(float(np.linalg.norm(self.x[i] - self.x[j])), 2)


def tool_end(path):
    """The simulated end of a tool from data/ridge_tool.txt or data/cage_end.txt: elements, places, and which atoms are held. The
    pair is first, and then the two germaniums that hold it."""
    rows = [line.split() for line in open(path) if not line.startswith("#")]
    rows = [r for r in rows if r[1] != "rest"]
    places = np.array([[float(v) for v in r[2:5]] for r in rows])
    return [r[0] for r in rows], places, np.array([r[1] in ("cut", "tool") for r in rows])


def say(**what):
    print(json.dumps(what), flush=True)
