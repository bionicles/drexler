"""Reads the pictures of reactions in ../data, and writes what the page's benches need of them."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def pictures(name):
    """All pictures of a file: which way they belong to, their number, energies by method, and the atoms: symbol and place, Å."""
    lines = (ROOT / f"crates/apm-md/data/{name}.xyz").read_text().splitlines()
    while lines:
        count, (way, number, *energies) = int(lines[0]), lines[1].split()
        rows = [line.split() for line in lines[2 : count + 2]]
        yield way, number, {by: float(value) for by, value in (entry.split("=") for entry in energies)}, [(row[0], [float(v) for v in row[1:]]) for row in rows]
        lines = lines[count + 2 :]


def places(atoms, kept):
    """Where these atoms are, one number after the other, as the page wants it."""
    return [round(value, 2) for i in kept for value in atoms[i][1]]


def publish(name, what):
    (ROOT / f"web/assets/bench/{name}.json").write_text(json.dumps(what, separators=(",", ":")) + "\n")
