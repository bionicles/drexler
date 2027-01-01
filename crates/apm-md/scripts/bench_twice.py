"""Writes what the page's bench shows about two rounds of one tool without a break: web/assets/bench/twice.json.

    uv run --python 3.11 --with numpy bench_twice.py

Pictures come from ../data/two_rounds.xyz. Its energies do not go along: on a bare row, they are wrong by an electronvolt or so. That file shows in each picture only the atoms that were calculated together. Here, all
of them are there all the time: what is still to come waits on the right, and takers that have done their work stand on the left. The
diamond stays where it is, and the tool is always above it.
"""

import re

import numpy as np

from pictures import pictures, publish
from two_rounds import fit

TOOL, CAGE = range(37), range(2, 37)
GAS = [range(37, 41), range(41, 45)]
TAKERS = [range(45 + 6 * n, 51 + 6 * n) for n in range(4)]
DIAMOND = 69
# How far above its first picture over the diamond the tool is loaded, and where things wait and where they end up, Å.
HIGH = np.array([0, 0, 12.0])
WAIT, USED = np.array([17.0, 0, 21.0]), np.array([-13.0, 0, 21.0])
BELOW = np.array([0, 0, -6.0])

STAGES = (
    ("begin", "The tool is empty. Two molecules of acetylene and four takers wait on the right. In the diamond below, a groove has two gaps."),
    ("loading", "A roller, which is not drawn, presses acetylene on to the two atoms of germanium."),
    ("loaded", "Both carbon atoms have bonded to the germanium, and the two atoms of germanium to each other."),
    ("taker-1", "A taker comes straight up, fetches the first hydrogen, and goes back with it."),
    ("taker-2", "The next taker fetches the second one. A bare pair of carbon atoms is left on the tool."),
    ("landing-at", "The tool comes down, turned so that the pair points to its places. Bond after bond closes."),
    ("landing-up", "The tool goes up again. The germanium lets go, and the pair stays."),
    ("closing", "The neighbours lean on the places below the new pair. We guide the first bond over a hill here. A separate calculation finds a second hill too."),
    ("empty", "The tool is empty again, with the same bonds as at the beginning."),
)

films = []
for title, _, _, atoms in pictures("two_rounds"):
    films.append((title, {int(place[3]): (name, np.array(place[:3])) for name, place in atoms}))
names = {number: name for _, atoms in films for number, (name, _) in atoms.items()}
count = len(names)
assert sorted(names) == list(range(count))


def turn_of(title):
    return max(0, int(title[0]) - 1) if title[0].isdigit() else 0


def first(word, number=None):
    return next(atoms for title, atoms in films if title.startswith(word) and (number is None or number in atoms))


def shape(atoms, numbers):
    return np.array([atoms[n][1] for n in numbers if n in atoms])


start = [shape(first(f"{turn + 1}-landing"), CAGE) for turn in range(2)]
at = np.zeros((count, 3))


def put(numbers, places):
    at[list(numbers)] = places


def park(numbers, where):
    put(numbers, at[list(numbers)] - at[list(numbers)].mean(0) + where)


def placed(title, atoms):
    """The turn and shift that take a picture to where the page shows it."""
    return (lambda x: x) if "landing" in title or "closing" in title else fit(shape(atoms, CAGE), start[turn_of(title)] + HIGH)


for group in (*GAS, *TAKERS):
    title, atoms = next(film for film in films if group[0] in film[1])
    put(group, placed(title, atoms)(shape(atoms, group)))
for n, gas in enumerate(GAS):
    park(gas, WAIT + [0, 5.0 * n, 6])
for n, taker in enumerate(TAKERS):
    park(taker, WAIT + n * BELOW)
around = first("1-landing")
on = [n for n in around if n >= DIAMOND]
put(on, shape(around, on))

shown, stages, now, gone = [], [], None, set()
for title, atoms in films:
    numbers = sorted(atoms)
    put(numbers, placed(title, atoms)(np.array([atoms[n][1] for n in numbers])))
    for n, taker in enumerate(TAKERS):
        # Its hydrogen goes with it.
        if n not in gone and re.match(rf"{n // 2 + 1}-taker-{n % 2 + 1}-gone", title):
            gone.add(n)
            park([*taker, GAS[n // 2][2 + n % 2]], USED + n * BELOW)
    word = next(k for k, (word, _) in enumerate(STAGES) if re.sub(r"^\d-", "", title).startswith(word))
    if (turn_of(title), word) != now:
        now = (turn_of(title), word)
        stages.append(dict(at=len(shown), turn=now[0], says=STAGES[word][1]))
    shown.append([round(value) for value in (100 * at).ravel()])

pair = {n for gas in GAS for n in gas[:2]}
kinds = "".join("*" if n in pair else {"Ge": "G", "H": "H"}.get(names[n], "T" if n in TOOL else "C") for n in range(count))
publish("twice", dict(atoms=[names[n] for n in range(count)], kinds=kinds, stages=stages, places=shown))
print(f"{len(shown)} pictures of {count} atoms, {len(stages)} stages")
