"""Check the saved row independently of the optimizer. python close_audit.py WORK"""
import argparse
from pathlib import Path

import numpy as np

from close_path import network
from close_row import Periodic
from one_row import ROW
from row_edge import slab
from row_shapes import NN
from two_rounds import LONGEST, bonds, norm


def audit(work, table=None):
    _, ideal, _, idx, cell = slab(len(ROW), True, ROW, True, centre=3)
    symbols, last, cleared, placed, grip = {}, {}, {}, {}, {}
    piece, tool, row = set(), set(), {}
    covered = {}
    records = sorted(work.glob('[0-9][0-9][0-9][0-9].npz'))
    lines = ["# frame title GFN2_eV Fx_nN Fy_nN Fz_nN step_work_eV max_free_component_eV_per_A"]

    def contacts(group):
        ids = sorted(group)
        names = [symbols[i] for i in ids]
        xyz = np.array([last[i] for i in ids])
        return {(ids[i], ids[j]) for i, j in network(names, xyz, cell)}

    def distance(i, j):
        delta = last[i] - last[j]
        return norm(delta - cell @ np.rint(delta/cell.diagonal()))

    for step, path in enumerate(records):
        with np.load(path) as frame:
            assert step == int(path.stem)
            title = str(frame['title'])
            ids, xyz, start = list(map(int, frame['ids'])), frame['x'], frame['start']
            assert len(set(ids)) == len(ids)
            held = set(frame['fixed'])
            energy, residual = float(frame['energy']), float(frame['residual'])
            for i, name, p, q in zip(ids, frame['names'], xyz, start):
                assert symbols.setdefault(i,name) == name
                if i in held:
                    np.testing.assert_allclose(p, q, atol=1e-10)
                if i in piece:
                    np.testing.assert_allclose(q, last[i], atol=1e-10)
                last[i] = p
        if title == 'begin':
            tool = set(ids)
            cage = bonds([symbols[i] for i in ids], xyz)
        if title == 'groove':
            piece = set(ids)
            original = contacts(piece)
            assert len(piece) == len(ideal)
            site = {s:ids[i] for s,i in idx.items()}
        if title.startswith('clearing-') and '-leaves-' in title:
            number = int(title.split('-')[1])
            tip = min(set(ids)-piece)
            column = sorted(ROW)[number-1][0]
            foot = site[column,column%2,0]
            h, = [i for i in piece if symbols[i]=='H' and distance(tip,i)<LONGEST['CH']]
            assert tuple(sorted((h,foot))) in original and distance(foot,h)>LONGEST['CH']
            cleared[number] = (h,foot,tip)
        if title == 'bare':
            taken = {h for h,_,_ in cleared.values()}
            assert len(taken) == len(ROW) and set(ids) == piece-taken
            piece = set(ids)
            expected = {link for link in original if not taken.intersection(link)}
            assert contacts(piece) == expected
        if title.endswith('-loaded'):
            gas = sorted(set(ids)-tool)
            assert len(gas)==4 and all(distance(c,g)<LONGEST['CGe'] for c,g in zip(gas,(0,1)))
        if '-taker-' in title and title.endswith('-leaves'):
            side = int(title.split('-')[2])-1
            h = gas[2+side]
            tip = max(ids)-5
            assert distance(h,tip)<LONGEST['CH'] and distance(gas[side],h)>LONGEST['CH']
        if '-landing-' in title:
            turn = int(title.split('-')[0])
            pair = sorted(set(ids)-piece-tool)
            assert len(pair) == 2
            assert placed.setdefault(turn,pair) == pair
            with np.load(work/f'hand-{step}.npz') as hand:
                pos, force = hand['pos'], hand['force']
                work_ev = 0.
                if turn in grip:
                    # Sum the work of each atom separately, including the turn.
                    work_ev = sum((p-q) @ (f+g) for p,q,f,g in zip(pos,prev,force,old))/(2*NN)
                np.testing.assert_allclose(work_ev,hand['work'],atol=1e-10)
                prev, old = pos, force
                grip.setdefault(turn,[]).append((norm(force.sum(0)), work_ev))
                lines.append(' '.join(map(str, [step,title,energy,*force.sum(0),work_ev,residual])))
        if title.endswith('-closing-rest'):
            turn = int(title.split('-')[0])
            piece.update(placed[turn])
            assert set(ids) == piece
            for end, atom in zip((1,0), placed[turn]):
                column = 2*Periodic.ORDER[turn-1]+end
                foot = site[column,end,0]
                row[column % len(ROW)] = atom
                expected.add(tuple(sorted((atom,foot))))
                print(title, atom, 'on', foot, distance(atom,foot))
                assert distance(atom,foot) < 1.65
            for i, atom in row.items():
                other = row.get((i+1) % len(ROW))
                if other is not None:
                    expected.add(tuple(sorted((atom, other))))
            changed = contacts(piece) ^ expected
            assert not changed, changed
        if title.endswith('-empty-again'):
            assert tool == set(ids) and cage == bonds([symbols[i] for i in ids], xyz)
        if title.startswith('covering-') and '-leaves-' in title:
            h = max(ids)-10
            assert distance(h,h+1) > LONGEST['CH']
            n = int(title.split('-')[1])-1
            column = 2*Periodic.ORDER[-1-n//2]+n%2
            owner = row[column % len(ROW)]
            assert distance(h,owner) < LONGEST['CH']
            covered[owner] = h
            expected.add(tuple(sorted((h,owner))))
            piece.add(h)
        if title == 'covered':
            assert piece == set(ids) and set(last) == set(range(len(last)))
            graph = contacts(piece)
            assert graph == expected and len(covered) == len(ROW)
            for i in piece:
                assert sum(i in link for link in graph) == (4 if symbols[i]=='C' else 1)
    for h,foot,tip in cleared.values():
        print('H', h, 'from', foot, 'to', tip, 'Å', distance(tip,h))
    for owner,h in covered.items():
        print('H', h, 'from', h+1, 'to', owner, 'Å', distance(h,owner))
    for turn, samples in grip.items():
        force, work = np.array(samples).T
        print(turn, 'peak nN', max(force), 'net eV', work.sum(), 'positive eV', work.clip(0).sum())
    print(len(records), 'frames, last', title, len(last), 'atoms seen,', len(cleared), 'hydrogens withdrawn')
    if table:
        table.write_text('\n'.join(lines)+'\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('work', type=Path)
    parser.add_argument('--table', type=Path)
    audit(**vars(parser.parse_args()))
