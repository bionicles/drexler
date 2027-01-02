"""Writes the zoo of short recordings for the page: web/assets/bench/zoo.json.

    uv run --python 3.11 --with numpy bench_zoo.py FOLDER

FOLDER holds the recordings (npz: x with pictures, copies and places in Å, ids, names). They come from molecular dynamics with a learned
force field at 75 °C. That force field has an error: the hill before the landing is 0.1 to 0.7 eV lower in it than in r2SCAN and PBE0. Molecules land
more easily here than they would, so the clips show where atoms go and not how often. Each clip keeps one copy, turned so that the new pair lies from
left to right.
"""

import sys
from pathlib import Path

import numpy as np

from pictures import publish

FOLDER = Path(sys.argv[1])
PICTURES = 60
PAIR, FEET, TOOLS = (45, 46), (140, 129), range(401, 500)
WORKS, FAILS, UNSURE = "Works here", "Fails", "Fails here, needs a retest"

# File, copy, first and last picture, name, how it ended, what one sees.
CLIPS = (
    ("hot/t3_path348K_150_30-35", 0, 0, -1, "The grabby neighbour", FAILS, "A bare pair of carbon atoms comes down on a tool. Its neighbour grabs one end too early. In 45 tries this way went right twice."),
    ("bridge/land_leftc_348K_150_4", None, 8, 90, "The guided landing", WORKS, "A whole acetylene keeps its hydrogens. The computer leads both ends down and then lets go. This went right 25 times out of 25."),
    ("bridge/land_bothc_348K_150_3", None, 8, 90, "The tight gap", WORKS, "The same guide, between two finished neighbours. The molecule closes the row."),
    ("bridge/zoo_stamp_leftc_348K_150_300", 0, 8, 34, "The slippery stamp", UNSURE, "A flat ring of carbon pushes the molecule down. It slides out sideways, ten times out of ten. A more accurate calculation pushes it the other way, so we don't trust this one yet."),
    ("bridge/zoo_cup_leftc_348K_150_600", 0, 8, 62, "The leaky cup", UNSURE, "Three blades form a roof over the molecule. It stays a little longer, then it slips out too, five times out of five. We have to repeat this one with better forces."),
    ("bridge/zoo_ring_left_348K_150_200", 0, 20, 92, "The butterfingers", FAILS, "Two atoms of germanium carry the molecule all the way. Close to the ground they drop it, and it flies off."),
    ("bridge/shoot_leftc_348K_1", 6, 0, 32, "The bouncer", FAILS, "No tool at all: we shoot the molecule at the gap. It bounces. Of 36 shots at different speeds, none landed right."),
)


def clip(file, copy, first, last, name, ending, says):
    """One recording as the page wants it, or nothing if it is not there yet."""
    path = FOLDER / f"{file}.npz"
    if not path.exists():
        print(f"no {path.name} yet")
        return None
    take = np.load(path, allow_pickle=True)
    ids, names, x = [int(i) for i in take["ids"]], [str(n) for n in take["names"]], take["x"].astype(float)
    x = (x if copy is None else x[:, copy])[first:last]
    x = x[np.linspace(0, len(x) - 1, min(PICTURES, len(x))).round().astype(int)]
    feet = x[0, [ids.index(foot) for foot in FEET]]
    along = np.append((feet[1] - feet[0])[:2], 0)
    along /= np.linalg.norm(along)
    turn = np.stack([along, np.cross([0, 0, 1], along), [0, 0, 1]])
    x = (x - feet.mean(0)) @ turn.T
    keep = [k for k, i in enumerate(ids) if i < 1000 and x[0, k, 2] > -3.2]
    kind = lambda i, element: "*" if i in PAIR else "G" if element == "Ge" else "H" if element == "H" else "T" if i < 37 or i in TOOLS else "C"
    return dict(
        name=name, ending=ending, says=says,
        atoms=[names[k] for k in keep],
        kinds="".join(kind(ids[k], names[k]) for k in keep),
        places=[[round(value) for value in (100 * shot[keep]).ravel()] for shot in x],
    )


clips = [made for made in (clip(*row) for row in CLIPS) if made]
publish("zoo", clips)
print([(c["name"], len(c["places"]), len(c["atoms"])) for c in clips])
