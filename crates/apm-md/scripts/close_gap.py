"""Check the actual third press. python close_gap.py WORK FRAME ... [--wide]

WORK holds row/NNNN.npz. Use identical atoms at approach, transfer and release.
"""
import argparse
import json
from collections import Counter
from pathlib import Path

import numpy as np
from scipy.spatial.distance import pdist

from close_row import Periodic
from close_slab import CORE, layers, shell
from one_row import ROW
from row_edge import slab
from two_rounds import CH, bonds, neighbours, unit


def gap_cut(work, frame, wide=False):
    with np.load(work/'row/0001.npz') as groove:
        offset = int(groove['ids'][0])
    with np.load(work/'row/0000.npz') as tool:
        cage = bonds(tool['names'], tool['x'])
    _, _, _, index, cell = slab(len(ROW), True, ROW, True, centre=3)
    at = {s: offset+i for s,i in index.items()}
    for k,p in enumerate(Periodic.ORDER[:3]):
        for end in (0, 1):
            at[2*p+end,0,1] = len(Periodic.TOOL)+4*k+1-end
    assert str(frame['title']).startswith('3-landing-')
    xyz = dict(zip(frame['ids'], frame['x']))

    def point(s):
        i,j,l = s
        atom = at[(i-4+2)%len(ROW)-2, j%2, l]
        return xyz[atom] + cell @ [(i-4+2)//len(ROW), j//2, 0]

    # Keep the incoming pair, both standing pairs and their supports. Leave
    # the ends bare where the next two pairs are absent. Include both Ge atoms.
    sites = [s for s in shell(1) if wide or s[2] >= 0 or s[0] in (4,5)]
    atoms = [('C', point(s)) for s in sites]
    links = [(s,o) for s in sites if s[2] != 1 for o in neighbours(s) if o not in sites]
    count = Counter(o for _,o in links)
    for s,o in links:
        direction = unit(point(o)-point(s))
        if count[o] == 2:
            # Two caps facing a common missing site would touch. Spread them to
            # the H–H spacing of a tetrahedron (cos angle = -1/3). The wider
            # cut includes the missing atoms and needs no such rotations.
            t, = [t for t,u in links if u == o and t != s]
            axis = unit(point(t)-point(s))
            normal = unit(direction - axis * (axis @ direction))
            along = (np.linalg.norm(point(t)-point(s))/CH - np.sqrt(8/3))/2
            direction = axis*along + normal*np.sqrt(1-along**2)
        atoms.append(('H',point(s)+CH*direction))
    # Use the Ge-H distance of germane. Lemierre et al. 2004, doi:10.1002/aoc.628.
    for ge in (0,1):
        atoms.append(('Ge',xyz[ge]))
        for a,b in sorted(cage):
            if a == ge and b >= 2:
                atoms.append(('H',xyz[ge]+1.525*unit(xyz[b]-xyz[ge])))
    assert len(atoms) == (48 if wide else 44)
    assert pdist([p for _,p in atoms]).min() > .95
    return atoms, [sites.index(s) for s in CORE], sum(s[2]==1 for s in sites)


def check(work, frames, wide, table=None):
    folder = work / ('gap48' if wide else 'gap44')
    folder.mkdir(exist_ok=True)
    for step in frames:
        dest = folder/f'{step}.json'
        with np.load(work/f'row/{step:04d}.npz') as f:
            atoms, core, row = gap_cut(work, f, wide)
            full = float(f['energy'])
            tag = str(f['title'])
        if dest.exists():
            data = json.loads(dest.read_text())
            assert data['tag'] == tag and data['slab'] == full
        else:
            seed = folder/f'{step}.npy'
            dm = np.load(seed) if seed.exists() else None
            dm, data = layers(full, atoms, core, row, tag, dm, checkpoint=seed)
            np.save(seed, dm)
            dest.write_text(json.dumps(data)+'\n')
        print(step, data, flush=True)
    if table:
        keys = 'tag atoms method slab cut total spin2 energy'.split()
        with table.open('w') as out:
            print('# close_row.xyz. Same active atoms in every picture.', file=out)
            print('# frame title atoms method slab_eV cut_eV cut_Hartree S2 combined_eV', file=out)
            for path in sorted(folder.glob('*.json')):
                data = json.loads(path.read_text())
                print(path.stem, *(data[k] for k in keys), file=out)


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('work', type=Path)
    p.add_argument('frames', type=int, nargs='+')
    p.add_argument('--wide', action='store_true')
    p.add_argument('--table', type=Path)
    check(**vars(p.parse_args()))
