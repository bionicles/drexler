"""Save the whole path and the two layers separately. Run with the quantum Python.

close_record.py SOURCE WORK
SOURCE contains p8-*.npz. WORK/relax contains the longer relaxed path.
"""
import argparse
import json
from pathlib import Path

import numpy as np

from close_path import tags
from pictures import ROOT
from row_rates import EV

DATA = ROOT / 'crates/apm-md/data'


def save(source, work):
    for n, folder in [(8, source), (12, work/'relax')]:
        with (DATA/f'close_p{n}.xyz').open('w') as out:
            for step, tag in enumerate(tags(source)):
                with np.load(folder/f'p{n}-{tag}.npz') as a:
                    assert a['periodic'] and (n == 8 or a['relaxed'])
                    print(len(a['x']), file=out)
                    print(f"p{n}-{tag}", step, f"gfn2={a['energy']:.12f}", file=out)
                    for i, (name, p) in enumerate(zip(a['names'], a['x'])):
                        print(name, *(f'{v:.10f}' for v in p), i, file=out)
    with (DATA/'close_energies.txt').open('w') as out:
        print('# Periodic row_edge slab, cell in Å from row_edge.slab(length, True).', file=out)
        print('# length shell atoms method point slab_eV cut_eV cut_Hartree S2 combined_eV', file=out)
        for path in sorted(work.glob('p8-*.json')) + sorted((work/'relax').glob('p12-*.json')):
            data = json.loads(path.read_text())
            assert np.isclose(data['energy']-data['slab'], EV*data['total']-data['cut'], rtol=1e-12)
            print(*(data[k] for k in 'length shell atoms method tag slab cut total spin2 energy'.split()), file=out)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path)
    parser.add_argument('work', type=Path)
    save(**vars(parser.parse_args()))
