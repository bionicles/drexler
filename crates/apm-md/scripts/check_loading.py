#!/usr/bin/env python3
"""Adds accurate energies to the ways that recharge.py has followed (r2SCAN, def2-SVP), for the page's test bench.

    uv run --python 3.11 --with pyscf==2.13.0 check_loading.py --cpu LOADING.json

The atoms stay where the fast method has put them. That one is off by more than an electronvolt on how firmly a tool holds
acetylene. All energies are from where the empty tool and the molecules are apart. Of the ways on which hydrogens go, only the
ends are checked: in between, electrons are shared by two radicals, and this method does not always find their lowest state.
What is there already is not computed again.
"""

import json
import sys

from check_pair import energy

path = sys.argv[-1]
film = json.load(open(path))


def rod(*atoms):
    return [(symbol, (0.0, 0.0, z)) for symbol, z in atoms]


def total(atoms):
    value, is_settled = energy(atoms)
    return value if is_settled else None


def at(way, step):
    places = way["places"][step]
    return [(symbol, tuple(places[3 * i : 3 * i + 3])) for i, symbol in enumerate(way["atoms"])]


wanted = [list(range(17)), [0, 10], [0, 10]]
if any(len(way.get("checked", [])) < len(steps) for way, steps in zip(film, wanted)):
    acetylene = total(rod(("C", -0.6), ("C", 0.6), ("H", -1.67), ("H", 1.67)))
    radical = total(rod(("C", -0.6), ("C", 0.6), ("H", -1.67)))
    apart = total(at(film[0], 0))
    # What has come and gone by then: a radical for each hydrogen, and one acetylene that it left as.
    others = [0.0, radical, 2 * radical - acetylene]
    for way, steps, other in zip(film, wanted, others):
        known = dict(way.get("checked", []))
        for step in steps:
            if step not in known and (value := total(at(way, step))) is not None:
                known[step] = round(value - apart - other, 2)
                print(way["name"], step, known[step], flush=True)
        way["checked"] = sorted(known.items())
    # Each way begins where the last one has ended, with the next molecule still far away.
    for before, way in zip(film, film[1:]):
        way["checked"][0] = (0, before["checked"][-1][1])
json.dump([{key: way[key] for key in ("name", "atoms", "apart", "checked", "places")} for way in film], open(path, "w"), separators=(",", ":"))
