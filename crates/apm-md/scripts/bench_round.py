"""Writes what the page's bench shows about one whole round of a tool: web/assets/bench/round.json.

    python3 bench_round.py

Each step is a way from ../data, where the atoms and the methods are explained. What is drawn are the pictures whose energy an accurate
method has checked, or all of them where there is none yet. A letter says how an atom is drawn: G germanium, T carbon of a tool or of an
arm, C any other carbon, H hydrogen, and * what the step is about.
"""

import json

from pictures import ROOT, pictures, places, publish

# Work in eV per nN Å. BIPM (2019), https://www.bipm.org/en/publications/si-brochure
WORK = 1e-9 * 1e-10 / 1.602176634e-19
PRESSED = 1.0  # by the roller that loads the tool, nN


def kinds(atoms, tools, about):
    return "".join("*" if i in about else "G" if name == "Ge" else "H" if name == "H" else "T" if i in tools else "C" for i, (name, _) in enumerate(atoms))


def climb(energies):
    """The highest climb from any place on the way to a later one."""
    return max(later - min(energies[: i + 1]) for i, later in enumerate(energies))


def step(name, says, data, way, tools, about, by="r2scan", also="pbe0", hidden=(), keep=lambda number: True):
    seen = [(energies, atoms) for which, number, energies, atoms in pictures(data) if which == way and by in energies and keep(number)]
    shown = [i for i in range(len(seen[0][1])) if i not in hidden]
    atoms = [seen[0][1][i] for i in shown]
    letters = "".join(kinds(seen[0][1], tools, about)[i] for i in shown)
    second = [energies[also] for energies, _ in seen if also in energies]
    top = max(range(len(seen)), key=lambda i: seen[i][0][by])
    return finish(name, says, [atom for atom, _ in atoms], letters, [energies[by] for energies, _ in seen], [places(all_, shown) for _, all_ in seen], round(climb(second), 2) if also in seen[top][0] else None)


def finish(name, says, atoms, letters, energy, where, second):
    """Puts the middle of what is there at the origin, and says how tall it is."""
    # What comes from far away does not count.
    near = where[len(where) // 2]
    middle = [(min(near[axis::3]) + max(near[axis::3])) / 2 for axis in range(3)]
    where = [[round(value - middle[k % 3], 2) for k, value in enumerate(all_)] for all_ in where]
    tall = max(near[2::3]) - min(near[2::3])
    return dict(name=name, says=says, atoms=atoms, kinds=letters, climb=round(climb(energy), 2), second=second, energy=[round(value, 3) for value in energy], tall=round(tall, 1), places=where)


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
    says = (f"The roller presses with {PRESSED:g} nanonewton. Its work accounts for {work:.2f} eV of the drop. "
            f"The germanium atoms then bond in a separate calculation with a {climb(settles):.3f} eV climb. "
            "The two paths start and end at slightly different shapes.")
    result = finish("It is loaded", says, atoms, letters, energy, [comes["places"][at] for at, _ in pressed], None)
    result["ring"] = finish("The ring closes", "The two germanium atoms meet.", atoms, letters, settles, [r for _, r in ring], None)
    return result


steps = [
    loading(),
    step("The first hydrogen goes", "A taker comes up from below, and pulls the first hydrogen off. The checked pictures go downhill. They skip the moment the hydrogen changes hands.", "first_from_ring", "first", range(37), {39}),
    step("The second hydrogen goes", "The pair of carbon atoms leans over to one side now. The next taker pulls the other hydrogen off. The checked pictures go downhill. There may be a climb between them.", "second_from_side", "second", range(37), {39}),
    step(
        "The pair is laid",
        "The tool comes down between two pairs that lie on the diamond already, and presses. One bond forms after the other. Only four pictures have been calculated accurately, and it may be higher between them.",
        "turned_landing", "down", range(30, 67), {28, 29}, hidden={*range(16, 21), 22, *range(67, 81)},
    ),
    step(
        "The tool is pulled off",
        "The machine pulls, and the germanium lets go. The tool goes back to the shape that it had before it was loaded. This was calculated with the tool turned another way.",
        "landing", "landing", range(30, 67), {28, 29}, hidden={*range(16, 21), 22, *range(67, 81)}, keep=lambda moved: float(moved) >= 1.2,
    ),
    step("A taker gives its hydrogen away", "A germanium atom has loosened the taker's grip. Now its hydrogen goes over to a crystal of germanium.", "onto_germanium", "first", (), {25}, hidden=range(9, 21)),
    step("And the next one, too", "Beside it, the next taker puts another one.", "onto_germanium", "second", (), {25}, hidden=range(9, 21)),
    step(
        "The top of a block is closed",
        "Some of the used takers have another way out: on the finished top of a block, they give their hydrogen to an open carbon.",
        "onto_diamond", "gives", range(61, 72), {65}, hidden={*range(25, 29), *range(30, 45), 46, *range(48, 51), 52},
    ),
    step(
        "The rest flies off",
        "Where the crystal is hot, two neighbours leave together, as gas. This was measured, too, and takes only 1.65 eV.",
        "leaving_pair", "leaves", (), {33, 34}, hidden=range(15, 31),
    ),
    step("The taker is made ready", "The machine pulls the used taker off its germanium. That bond gives way first. The line comes from a learned force field. Two accurate methods say that it takes 4.6 and 4.8 eV in all.", "pulling_off", "pulled", range(1, 10), (), by="net"),
]
# Steps in which the machine does the work, or heat that the mill does not have. All others have to go by themselves.
for one, drives in ((steps[4], "machine"), (steps[8], "heat"), (steps[9], "machine")):
    one["drives"] = drives
# The lowest wrong ways that we have found, eV above the beginning: a carbon of the taker grips the crystal. For the first taker by
# r2SCAN (see onto_germanium.txt), for the second by the learned force field.
steps[5]["wrong"], steps[6]["wrong"] = 2.36, 1.9
for one in steps[1:3]:
    one["transferUnchecked"] = True
publish("round", steps)
for one in steps:
    print(f'{one["name"]:34s} {len(one["places"]):2d} pictures, {len(one["atoms"])} atoms, {one["tall"]} Å tall, climbs {one["climb"]} / {one["second"]}, ends {one["energy"][-1]}')
