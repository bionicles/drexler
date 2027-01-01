"""Compute two reversible waits from sampled energies. Run with the quantum Python.

close_times.py WORK
"""
import argparse
import json
from math import expm1, log
from pathlib import Path

import numpy as np
from scipy.constants import Boltzmann, elementary_charge, zero_Celsius

from row_rates import EV, late, paths, rate, rises, wait
from two_rounds import LAYER

# Design inputs from crates/apm-core/src/mill.rs, MAX_PAIRS and mistakes_allowed.
# Half of the thickest blocks must survive six kinds of error in 13 steps.
PAIRS = 14 * 9 * 6**2 * round(.63 / 3**16 / (LAYER * 1e-10))
MISS = -expm1(log(.5) / PAIRS) / (6 * 13)
AVAILABLE = .85e-3  # Requested time to the next drum, s.


def limits(temperature):
    # Invert Eyring's law for a single irreversible change, row_rates.rate.
    kt = Boltzmann * temperature / elementary_charge
    return kt * log(AVAILABLE * rate(0, temperature) / -log(MISS))


def waits(hills, temperature):
    # Shift both tops relative to fixed rests. A top cannot be below either rest.
    for shift in (-.1, 0., .1):
        raised = hills + np.maximum(shift, -np.tile(np.minimum(hills[:2], hills[2:]), 2))
        rates = [rate(b, temperature) for b in raised]
        yield wait(rates, MISS), late(AVAILABLE, *rates)


def profiles(work):
    runs = {}
    for path in [*work.glob("p8-*.json"), *(work/"relax").glob("p12-*.json")]:
        record = json.loads(path.read_text())
        key = record["length"], record["shell"], record["method"]
        runs.setdefault(key, {})[record["tag"]] = record
    for key, data in sorted(runs.items()):
        if not all(k in data for k in ("open", "free1", "free2")) or not all(
                any(k.startswith(f"foot{i}-") for k in data) for i in (1, 2)):
            continue
        energy = lambda k: data[k]["energy"]
        peaks = [max((k for k in data if k.startswith(f"foot{i}-")), key=energy)
                 for i in (1, 2)]
        tags = ["open", peaks[0], "free1", peaks[1], "free2"]
        points = [(energy(k)/EV, 0., k not in peaks) for k in tags]
        yield (key, peaks), rises(points, 0.)


def report(work):
    print("pairs, misses/step", PAIRS, MISS)
    for name, hills in [(name, rises(samples, 0.)) for name, samples in paths()
                        if name.startswith("round ")] + list(profiles(work)):
        print(name, "forward, reverse eV", hills)
        for celsius in (75, 45):
            temperature = celsius + zero_Celsius
            print(celsius, "C, ceiling eV", limits(temperature),
                  "seconds, miss at deadline (-0.1, central, +0.1 eV)", list(waits(hills, temperature)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    report(**vars(parser.parse_args()))
