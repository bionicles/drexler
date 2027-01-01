"""Writes what the page's bench shows about one whole round of a tool: web/assets/bench/round.json.

    python3 bench_round.py  # with the NumPy and SciPy used by row_rates.py

Each step is a way from ../data, where the atoms and the methods are explained. What is drawn are the pictures whose energy an accurate
method has checked, or all of them where there is none yet. A letter says how an atom is drawn: G germanium, T carbon of a tool or of an
arm, C any other carbon, H hydrogen, and * what the step is about.
"""

import json

from pictures import ROOT, pictures, places, publish
from row_rates import EV, paths

# Work in eV per nN Å. BIPM (2019), https://www.bipm.org/en/publications/si-brochure
WORK = 1e-9 * 1e-10 / 1.602176634e-19
PRESSED = 1.0  # Assumed roller load in nN, apm-core/src/mill.rs ROLLER.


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
    comes = json.loads((ROOT / "web/assets/bench/loading.json").read_text())[0]
    pressed = [(at, energy - PRESSED * WORK * (comes["apart"][0] - comes["apart"][at])) for at, energy in comes["checked"]]
    atoms = comes["atoms"]
    letters = "".join("*" if i >= len(atoms) - 4 else "G" if name == "Ge" else "H" if name == "H" else "T" for i, name in enumerate(atoms))
    # The last pressed frame and the first ring frame have different Ge spacings.
    # Keep both references. No energy has been calculated across that gap.
    ring = [(e["r2scan"], places(a, range(len(atoms)))) for _, _, e, a in pictures("ring_of_four")]
    work = comes["checked"][-1][1] - pressed[-1][1]
    energy = [e for _, e in pressed]
    settles = [e for e, _ in ring]
    says = (f"Assume a {PRESSED:g} nN push on a free molecule. The roller supplies {work:.2f} eV. "
            "We do not know how the pocket opens.")
    result = finish("The roller loads the tool", says, atoms, letters, energy, [comes["places"][at] for at, _ in pressed], None)
    result["ring"] = finish("The ring closes", "The two germanium atoms bond. This calculation starts at a different spacing. "
                            "We do not know how fast the electrons rearrange.", atoms, letters, settles, [r for _, r in ring], None)
    # ωB97M-V totals (hartree) in out/work/cpu/{better_hold_GeGe_empty,better_hold_acetylene,ring4_better}.txt.
    # Transfer the paired minus triplet shift from r²SCAN, FINDINGS.md "HOLD, REFERENCE".
    # Mardirossian & Head-Gordon (2016), doi:10.1063/1.4952647. CODATA conversion in row_rates.
    result["hold"] = EV * ((-4737.348974 - 77.324291) - (-4814.728984) + (-4813.559943 + 4813.557))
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
    result = finish("The two lower bonds close", "We guided the atoms on this small piece. The neighbours must let go first.", [name for name, _ in atoms],
                    kinds(atoms, (), pair), [e for _, e in first["way"]], where, None)
    result["closing"] = list(cuts.values())
    return result


steps = [
    loading(),
    step("The first hydrogen goes", "A taker comes up from below, and pulls the first hydrogen off. The checked pictures go downhill. They skip the moment the hydrogen changes hands.", "first_from_ring", "first", range(37), {39}, transferUnchecked=True),
    step("The second hydrogen goes", "The pair of carbon atoms leans over to one side now. The next taker pulls the other hydrogen off. The checked pictures go downhill. There may be a climb between them.", "second_from_side", "second", range(37), {39}, transferUnchecked=True),
    step(
        "The pair lands",
        "The pair lands between two others. Four checked pictures show three bonds forming. We may have missed a higher point.",
        "turned_landing", "down", range(30, 67), {28, 29}, hidden={*range(16, 21), 22, *range(67, 81)},
    ),
    step(
        "The tool is pulled off",
        "The pair stays when the tool lifts. This test used a different tool angle.",
        "landing", "landing", range(30, 67), {28, 29}, hidden={*range(16, 21), 22, *range(67, 81)}, keep=lambda moved: float(moved) >= 1.2, drives="machine",
    ),
    closing(),
    # Competing carbon grip, eV above separated parts. First site from onto_germanium.txt.
    # Use the second site's lower estimate from out/work/studies/FINDINGS.md "GERMANIUM CRYSTAL: SECOND HYDROGEN".
    # The learned model's 1.9 eV starts from a different minimum.
    step("First H to crystal", "A germanium atom has loosened the taker's grip. Now its hydrogen goes over to a crystal of germanium.", "onto_germanium", "first", (), {25}, hidden=range(9, 21), crystal=True, wrong=2.36),
    step("Second H to crystal", "Beside it, the next taker puts another one.", "onto_germanium", "second", (), {25}, hidden=range(9, 21), crystal=True, wrong=1.2),
    step(
        "The top of a block is closed",
        "A prepared taker gives hydrogen to the block. We still need to follow it from the crystal to this spot.",
        "onto_diamond", "gives", range(61, 72), {65}, hidden={*range(25, 29), *range(30, 45), 46, *range(48, 51), 52}, cap=True,
    ),
    step(
        "The rest flies off",
        "On a separately heated crystal, two neighbours leave as gas. The crystal bench uses a measured barrier.",
        "leaving_pair", "leaves", (), {33, 34}, hidden=range(15, 31), drives="heat",
    ),
    step("The taker is made ready", "The machine pulls the used taker off its germanium. That bond gives way first. The line comes from a learned force field. Two accurate methods say that it takes 4.6 and 4.8 eV in all.", "pulling_off", "pulled", range(1, 10), (), by="net", drives="machine"),
]
publish("round", steps)
for one in steps:
    print(f'{one["name"]:34s} {len(one["places"]):2d} pictures, {len(one["atoms"])} atoms, {one["tall"]} Å tall, climbs {one["climb"]} / {one["second"]}, ends {one["energy"][-1]}')
