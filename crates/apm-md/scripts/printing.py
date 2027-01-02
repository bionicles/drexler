"""Assemble the checked approach and two return trials. No interpolation between paths.
Run with the quantum Python used for surfaces.py. See ../data/printing.txt.
"""
from pathlib import Path
import os
import sys

ROOT = Path(__file__).resolve().parents[3]
BASE = ROOT / "out/work/studies/mend/pocket"
os.chdir(BASE / "direct")
sys.path.insert(0, str(Path.cwd()))
from surfaces import frames, geom
from values import read_energies


def write(out, name, key, atoms, **energy):
    print(len(atoms), file=out)
    print(name, key, *(f"{k}={v:.6f}" for k, v in energy.items()), file=out)
    for atom in atoms:
        print(atom.symbol, *(f"{v:.6f}" for v in atom.position), file=out)


def assemble(out):
    data = read_energies()
    for key in "B8 B3 D00.25 D00.5 D00.75 G4 W0 W3".split():
        checks = {}
        for size, method in (("tip", "r2scan"), ("tip", "pbe0"), ("full", "r2scan")):
            series = data[size, method]
            if key in series:
                checks[method if size == "tip" else size] = series[key][0] - series["B8"][0]
        write(out, "capture", key, geom(key), **checks)
    # The far reference is stored last in each series.
    trials = list(frames(BASE / "strip/pressed.xyz"))
    for way in ("first", "second"):
        points = [(s.split(), a) for s, a in trials if s.startswith(way)]
        assert points[-1][0][1] == "far"
        for (_, target, energy), a in points[-1:] + points[:-1]:
            write(out, way, target, a, net=float(energy))


if __name__ == "__main__":
    with (ROOT / "crates/apm-md/data/printing.xyz").open("w") as out:
        assemble(out)
