"""A used taker puts its hydrogen on a pair of germanium atoms: how high is the hill, and what could go wrong?

    python learned.py serve                                             (in another window: see there)
    uv run --python 3.11 --with "numpy<2.3" onto_germanium.py first|second OUT.xyz [lower=0.3] [aside=0.3,0] [rivals=1] [pair=Sn] [arm=1]

Starts from the pictures in ../data/onto_germanium.xyz, where the atoms are explained. `lower` and `aside` (along the pair, and across it)
move the taker by so many Å. All pictures of a way are relaxed at the same time, each held at its number: the distance of the hydrogen from
the carbon that lets go of it, minus its distance from its goal. With `rivals`, a carbon of the taker is drawn to an atom of the pair
instead. With `pair=Sn`, the pair is of tin, on the same crystal.
With `arm=1`, the germanium that loosens the hydrogen sits on three carbons, as on its arm, instead of on hydrogens. Prints energies above the taker far away, eV.
"""

import contextlib
import io
import json
import sys
from pathlib import Path

import numpy as np

from learned import Learned, fall

PICTURES = Path(__file__).parent.parent / "data" / "onto_germanium.xyz"
PAIR = (0, 1)
LETS_GO, INNER, HELD, HOPS = 21, 22, (23, 24), 25
CRYSTAL = range(6, 21)  # what is held of it
TAKER = slice(21, 32)
TIN = 0.4, 0.2  # how much further out a pair of tin sits, and how much longer its bonds to hydrogen are, Å
STIFF = 30.0  # of the springs that hold a picture at its number, eV/Å²


def read(which):
    """The pictures of one hydrogen's way: what atoms, and where, by number. The first is far away."""
    lines, found = PICTURES.read_text().splitlines(), {}
    while lines:
        count, (name, number, *_) = int(lines[0]), lines[1].split()
        rows = [line.split() for line in lines[2 : count + 2]]
        if name == which:
            found[number] = np.array([[float(v) for v in row[1:]] for row in rows])
            symbols = [row[0] for row in rows]
        lines = lines[count + 2 :]
    return symbols, found


def pull(x, force, i, j, tension):
    """Draws atoms i and j of each picture together."""
    apart = x[:, i] - x[:, j]
    apart *= (tension / np.linalg.norm(apart, axis=1))[:, None]
    force[:, i] -= apart
    force[:, j] += apart


def distance(x, i, j):
    return np.linalg.norm(x[:, i] - x[:, j], axis=1)


def hops(h, leaves, goal):
    """Holds a hydrogen where its distance from the atom that it leaves, minus that from its goal, is what is wanted."""

    def hold(x, force, wanted):
        tension = STIFF * (distance(x, h, leaves) - distance(x, h, goal) - wanted)
        pull(x, force, h, leaves, tension)
        pull(x, force, h, goal, -tension)

    return hold


def follow(field, name, start, far, goals, hold, look, out, held=(*CRYSTAL, *HELD)):
    """Relaxes one picture for each goal, and the one far away, all with some atoms held, and writes them down."""
    free = np.ones(len(far), bool)
    free[[*held]] = False
    goals = np.array(goals)

    def push(x, _):
        force = -field.energies(x)[1]
        hold(x[:-1], force[:-1], goals)
        return np.where(free[None, :, None], force, 0), {}

    with contextlib.redirect_stdout(io.StringIO()):
        x, _, worst = fall(np.array([*start, far]), push, 180, 0.05, stride=0.04)
    energy = field.energies(x)[0]
    energy = energy[:-1] - energy[-1]
    seen = {key: distance(x[:-1], i, j).round(2).tolist() for key, (i, j) in look.items()}
    print(json.dumps(dict(way=name, goal=goals.tolist(), eV=energy.round(3).tolist(), top=round(float(energy.max()), 3), push=round(worst, 3), **seen)))
    with open(out, "a") as file:
        for picture, goal, value in zip(x, [*goals, "far"], [*energy, 0.0]):
            rows = "".join("%-2s %8.3f %8.3f %8.3f\n" % (symbol, *place) for symbol, place in zip(field.symbols, picture))
            file.write(f"{len(picture)}\n{name} {goal} {value:.3f}\n{rows}")


def on_an_arm(symbols, x, germanium):
    """Puts methyl groups in place of the hydrogens on this atom. Returns which atoms the three new carbons are, too."""
    x, symbols = x.copy(), list(symbols)
    caps = [atom for atom, symbol in enumerate(symbols) if symbol == "H" and np.linalg.norm(x[atom] - x[germanium]) < 1.8]
    for cap in caps:
        way = (x[cap] - x[germanium]) / np.linalg.norm(x[cap] - x[germanium])
        x[cap], symbols[cap] = x[germanium] + 1.96 * way, "C"
        side = np.cross(way, [0.3, 0.5, 0.8])
        side /= np.linalg.norm(side)
        for angle in np.arange(3) * 2 * np.pi / 3:
            x = np.vstack([x, x[cap] + 0.37 * way + 1.03 * (np.cos(angle) * side + np.sin(angle) * np.cross(way, side))])
            symbols.append("H")
    return symbols, x, caps


def main():
    which, out, *rest = sys.argv[1:]
    options = dict(entry.split("=") for entry in rest)
    symbols, pictures = read(which)
    goal, other = PAIR if which == "first" else PAIR[::-1]
    if options.get("pair") == "Sn":
        symbols = ["Sn" if atom in PAIR else symbol for atom, symbol in enumerate(symbols)]
        for x in pictures.values():
            x[[*PAIR], 2] += TIN[0]
            x[TAKER.start :, 2] += sum(TIN)
    # With the first hydrogen there, two bonds are open before the second goes over, and none afterwards.
    field = Learned(symbols, 1 if which == "first" else [0, 2])
    along, across = (float(v) for v in options.get("aside", "0,0").split(","))
    for x in pictures.values():
        x[TAKER] += [along, across, -float(options.get("lower", 0))]
    held = [*CRYSTAL, *HELD]
    if "arm" in options:
        armed = {number: on_an_arm(symbols, x, HELD[1]) for number, x in pictures.items()}
        symbols, _, carbons = next(iter(armed.values()))
        pictures, held = {number: x for number, (_, x, _) in armed.items()}, [*CRYSTAL, HELD[0], *carbons]
        field = Learned(symbols, field.open_bonds)
    far, over = pictures.pop("far"), pictures.pop("over")
    look = {"C-H": (LETS_GO, HOPS), "H-Ge": (HOPS, goal), "pair": PAIR, "C-Ge": (LETS_GO, HELD[1])}
    hop = hops(HOPS, LETS_GO, goal)
    follow(field, "hydrogen goes over", [*pictures.values(), over], far, [*map(float, pictures), 1.3], hop, look, out, held)
    if "rivals" not in options:
        return
    for name, i, j in (("outer carbon grips its goal", LETS_GO, goal), ("inner carbon grips the other atom", INNER, other), ("inner carbon grips the goal", INNER, goal)):
        grip = lambda x, force, goals, i=i, j=j: pull(x, force, i, j, STIFF * (distance(x, i, j) - goals))
        goals = [3.6, 3.2, 2.9, 2.7, 2.55, 2.4, 2.25, 2.1]
        follow(field, name, [next(iter(pictures.values()))] * len(goals), far, goals, grip, {**look, "grip": (i, j)}, out, held)


if __name__ == "__main__":
    main()
