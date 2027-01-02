"""Writes what the page's bench shows about one whole round of a tool: web/assets/bench/round.json.

    python3 bench_round.py  # with the NumPy and SciPy used by row_rates.py

Each step is a way from ../data, where the atoms and the methods are explained. What is drawn are the pictures whose energy an accurate
method has checked, or all of them where there is none yet. A letter says how an atom is drawn: G germanium, T carbon of a tool or of an
arm, C any other carbon, H hydrogen, and * what the step is about.
"""


from math import hypot

from scipy.constants import elementary_charge

from pictures import ROOT, pictures, places, publish
from row_rates import EV, paths

def kinds(atoms, tools, about):
    return "".join("*" if i in about else "G" if name == "Ge" else "H" if name == "H" else "T" if i in tools else "C" for i, (name, _) in enumerate(atoms))


def climb(energies):
    """The highest climb from any place on the way to a later one."""
    return max(later - min(energies[: i + 1]) for i, later in enumerate(energies))


def step(name, says, data, way, tools, about, by="r2scan", also="pbe0", hidden=(), keep=lambda number: True, **details):
    seen = [(energies, atoms) for which, number, energies, atoms in pictures(data) if which == way and by in energies and keep(number)]
    shown = [i for i in range(len(seen[0][1])) if i not in hidden]
    atoms = [seen[0][1][i] for i in shown]
    letters = "".join(kinds(seen[0][1], tools, about)[i] for i in shown)
    second = [energies[also] for energies, _ in seen if also in energies]
    top = max(range(len(seen)), key=lambda i: seen[i][0][by])
    result = finish(name, says, [atom for atom, _ in atoms], letters, [energies[by] for energies, _ in seen],
                    [places(all_, shown) for _, all_ in seen], round(climb(second), 3) if also in seen[top][0] else None)
    if details.get("transferUnchecked"):
        result["climb"] = None
    return {**result, **details}


def finish(name, says, atoms, letters, energy, where, second):
    """Puts the middle of what is there at the origin, and says how tall it is."""
    # What comes from far away does not count.
    near = where[len(where) // 2]
    middle = [(min(near[axis::3]) + max(near[axis::3])) / 2 for axis in range(3)]
    where = [[round(value - middle[k % 3], 2) for k, value in enumerate(all_)] for all_ in where]
    tall = max(near[2::3]) - min(near[2::3])
    return dict(name=name, says=says, atoms=atoms, kinds=letters, climb=round(climb(energy), 3), second=second, energy=[round(value, 3) for value in energy], tall=round(tall, 1), places=where)


def loading():
    result = step("Capture in the lock", "Both carbons approach one germanium. The coordinates show the whole head. The two energy estimates use a smaller cut. We do not know how many molecules stick.",
                  "printing", "capture", range(37), set(range(37, 41)))
    result["ring"] = step("The ring closes", "Both carbons already touch the head. This separate test starts at another spacing. How the two paths join is open.",
                          "ring_of_four", "settles", range(37), set(range(37, 41)))
    return result


def slab(length):
    """The same bonds in a slab that repeats (row_edge.py): r²SCAN on 44 atoms, and the strain of the rest by the fast method."""
    rows = [line.split() for line in (ROOT / "crates/apm-md/data/close_energies.txt").read_text().splitlines() if line[0] != "#"]
    energy = {row[4]: float(row[9]) / EV for row in rows if row[:4] == [str(length), "1", "44", "r2scan"]}
    # Sites run along the row from the top layer down, with the new pair in the middle: see row_edge.slab.
    pair = (length // 2 - 1, length // 2)
    height = {way.split("-", 1)[1]: sum(atoms[i][1][2] for i in pair) / len(pair) for way, _, _, atoms in pictures(f"close_p{length}")}
    return [(energy[at], height[at], not at.startswith("foot")) for at in height if at in energy]


def closing():
    """One movie of the small cut. Keep every cut's energy zero, rest points and pair heights separate."""
    frames = list(pictures("row_closing"))
    atoms = frames[0][3]
    pair = (4, 5)
    names = {"bs": "Small piece", "triplet": "Small piece, other electron spins", "wb97mv": "Small piece, finer method"}
    cuts = {}

    def add(name, label, samples):
        start = samples[0][0]
        cuts[name] = dict(label=label, way=[[z, (e - start) * EV] for e, z, _ in samples],
                          rests=[i for i, (_, _, rest) in enumerate(samples) if rest])

    for name, samples in paths():
        if name in names:
            label = names[name]
        else:
            label = f"Deeper piece, {['first', 'second'][int(name.split()[1]) - 1]} gap"
        add(name, label, samples)

    # row_rates only times complete paths. Show the two hybrid points as a partial check.
    if "wb97mv" not in cuts:
        add("wb97mv", names["wb97mv"],
            [(e["wb97mv"], sum(a[i][1][2] for i in pair) / len(pair), tag == "f0")
             for tag, _, e, a in frames if "wb97mv" in e])

    for length in (8, 12):
        add(f"slab{length}", f"Slab without edges, {length} sites", slab(length))

    first = cuts["bs"]
    where = [[v for _, position in a for v in position[:3]] for _, _, e, a in frames if "bs" in e]
    result = finish("Comparison on a small piece", "This is a separate test of the lower bonds. We guided the atoms here. The neighbours must let go first.", [name for name, _ in atoms],
                    kinds(atoms, (), pair), [e for _, e in first["way"]], where, None)
    result["closing"] = list(cuts.values())
    return result


def placement():
    # Keep one reference for the entire press and withdrawal. close_row.txt
    # numbers the two carbons of this load 45 and 46 throughout.
    grips = (ROOT / "crates/apm-md/data/close_grip.txt").read_text().splitlines()[1:]
    forces = {int(row[0]): (row[1], float(row[2]), hypot(*map(float, row[3:6]))) for row in map(str.split, grips)}
    images = [(forces[int(k)], atoms) for name, k, _, atoms in pictures("close_row") if name.startswith("3-landing-")]
    atoms = images[0][1]
    ids = [int(p[3]) for _, p in atoms]
    assert all([int(p[3]) for _, p in a] == ids for _, a in images)
    # The fourth coordinate in close_row is the permanent atom number.
    xyz = [places([(el, p[:3]) for el, p in frame], range(len(atoms))) for _, frame in images]
    kinds_ = kinds(atoms, range(37), {ids.index(45), ids.index(46)})
    peaks = [max(f for name, _, f in forces.values() if name.startswith(str(turn))) for turn in (1, 2, 3)]
    energy = [e - images[0][0][1] for (_, e, _), a in images]
    # Only six frames of the gap have a second calculation. Keep the
    # partial path separate from the energy trace for the whole stroke.
    cut = (ROOT / "crates/apm-md/data/close_gap.txt").read_text().splitlines()
    checked = [float(line.split()[-1]) for line in cut if line and not line.startswith("#")]
    step = finish("The third pair lands", "A repeating slab in GFN2-xTB. The head tilts twelve degrees. One lower bond forms on the press and the other on the first lift. The second energy estimate uses a 44-atom cut and stops at that lift.",
                  [el for el, _ in atoms], kinds_, energy, xyz, round(climb(checked), 3))
    lifts = [max(f for name, _, f in forces.values() if name.startswith(f"{turn}-landing-up-")) for turn in (1, 2, 3)]
    short = [hypot(e["fx"], e["fy"], e["fz"]) for _, z, e, _ in pictures("printing_press") if float(z) < 1.6]
    return dict(step, drives="machine", peaks=peaks, lifts=lifts, short=short, forces=[f for (_, _, f), _ in images])


def reset():
    path = [(float(z), e["net"]) for _, z, e, _ in pictures("pulling_off")]
    # eV/Å to nN. BIPM 2019, https://www.bipm.org/en/publications/si-brochure
    force = max((b - a) / (y - x) for (x, a), (y, b) in zip(path, path[1:])) * elementary_charge / 1e-19
    return step("The taker is made ready", "The machine pulls the used taker off its germanium. That bond gives way first. The line comes from a learned force field. Two accurate methods give 4.6 and 4.8 eV in all.",
                "pulling_off", "pulled", range(1, 10), (), by="net", drives="machine", reset=force)


steps = [
    loading(),
    step("The first hydrogen goes", "A taker comes up from below, and pulls the first hydrogen off. The checked pictures go downhill. They skip the moment the hydrogen changes hands.", "first_from_ring", "first", range(37), {39}, transferUnchecked=True),
    step("The second hydrogen goes", "The pair of carbon atoms leans over to one side now. The next taker pulls the other hydrogen off. The checked pictures go downhill. There may be a climb between them.", "second_from_side", "second", range(37), {39}, transferUnchecked=True),
    placement(),
    closing(),
    step("First H to the head", "The first taker gives its hydrogen to an isolated pair. The calculation uses a short cage and a learned force field.",
         "printing", "first", range(21, 32), {25}, by="net", transferUnchecked=True),
    step("Second H to the head", "The other hydrogen can join it. Pairing the electrons lowers one checked point from 1.31 to 0.31 eV. We cannot time this change yet.",
         "printing", "second", range(21, 32), {25}, by="net", transferUnchecked=True),
    step(
        "The top of a block is closed",
        "A prepared taker gives hydrogen to the block. We still need to follow it from the local store to this spot.",
        "onto_diamond", "gives", range(61, 72), {65}, hidden={*range(25, 29), *range(30, 45), 46, *range(48, 51), 52}, cap=True,
    ),
    step(
        "The rest flies off",
        "Hydrogen leaves a heated germanium surface in pairs. The lock estimate borrows this result for isolated heads.",
        "leaving_pair", "leaves", (), {33, 34}, hidden=range(15, 31), drives="heat",
    ),
    reset(),
]
publish("round", steps)
for one in steps:
    print(f'{one["name"]:34s} {len(one["places"]):2d} pictures, {len(one["atoms"])} atoms, {one["tall"]} Å tall, climbs {one["climb"]} / {one["second"]}, ends {one["energy"][-1]}')
