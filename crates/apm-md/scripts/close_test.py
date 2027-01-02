"""Run with python -m unittest close_test in this folder."""
import unittest

import numpy as np
from scipy.constants import elementary_charge, physical_constants
from scipy.linalg import expm

from close_path import extend, network
from close_row import relax_tool
from close_slab import CORE, cluster, shell
from close_times import AVAILABLE, MISS, limits, rate, waits
from one_row import ROW
from pictures import ROOT, pictures
from row_edge import slab
from two_rounds import LONGEST, bonds, neighbours, place


class Closure(unittest.TestCase):
    def test_missed_support(self):
        # The same two neighbours catch the load in all three rests.
        # Which row carbon ends up closest to the contested support?
        rests = {}
        for title, _, data, atoms in pictures('close_misses'):
            x = {int(i): np.array(p) for _, (*p, i) in atoms}
            for a, b in ((45, 42), (46, 37), (46, 129)):
                self.assertLess(np.linalg.norm(x[a] - x[b]), LONGEST['CC'])
            near = [i for i in (42, 45) if np.linalg.norm(x[i] - x[140]) < LONGEST['CC']]
            self.assertEqual(near, [45] if title == 'closed' else [42])
            rests[title] = data['gfn2']
        for miss in ('across', 'tilt'):
            self.assertGreater(rests[miss], rests['closed'])

    def test_early_lifts(self):
        cell = slab(len(ROW), True)[-1]
        for turn in (1, 2):
            reference = [a for t,_,_,a in pictures('close_row')
                         if t.startswith(f'{turn}-landing-up-')][-1]
            def contacts(atoms):
                names, records = zip(*atoms)
                return network(names, np.array(records)[:,:3], cell)
            frames = list(pictures(f'close_early{turn}'))
            self.assertLess(max(data['nN'] for _,_,data,_ in frames), 3.)
            final = frames[-1][-1]
            self.assertEqual([(n,p[-1]) for n,p in reference], [(n,p[-1]) for n,p in final])
            self.assertEqual(contacts(reference), contacts(final))

    def test_transfer(self):
        # Compare energy differences to the forces file and the cut energies
        # separately. Find the two transfers by following the atoms in the film.
        folder = ROOT/'crates/apm-md/data'
        forces = np.loadtxt(folder/'close_grip.txt', usecols=(0,2))
        slab = dict(forces)
        checked = np.loadtxt(folder/'close_gap.txt', usecols=(0,5,6,8))
        frame, low, high, total = checked.T
        hartree = physical_constants["Hartree energy"][0]/elementary_charge
        np.testing.assert_allclose(np.diff(total), np.diff([slab[i] for i in frame])
                                   + hartree*np.diff(high)-np.diff(low), atol=1e-8)
        changes = []
        for title, number, _, atoms in pictures("close_row"):
            if not title.startswith('3-landing-'):
                continue
            x = {int(i):np.array(p) for _,(*p,i) in atoms}
            feet = [np.linalg.norm(x[c]-x[f])<1.65 for c,f in ((45,140),(46,129))]
            count = sum(feet)
            if count > len(changes):
                self.assertIn(int(number), frame)
                self.assertIn(int(number)-1, frame)
                changes.append(title.split('-')[2])
        self.assertEqual(changes, ['at','up'])

    def test_film(self):
        # Rebuild the expected contact list from the lattice without using the
        # optimizer's list of neighbours or any of its saved bond lengths.
        _, _, fixed, _, cell = slab(len(ROW), True, ROW, True, centre=3)
        symbols, returned, cargo, taken = {}, [], [], set()
        for n, (title, number, _, atoms) in enumerate(pictures('close_row')):
            self.assertEqual(n, int(number))
            x = {int(i): np.array(p) for _, (*p,i) in atoms}
            self.assertEqual(len(atoms), len(x))
            for symbol, (*_,i) in atoms:
                self.assertEqual(symbols.setdefault(i,symbol), symbol)
            if title == 'begin':
                cage = bonds([a for a,_ in atoms], np.array(list(x.values())))
                tool = set(x)
            if title == 'groove':
                start = min(x)
                bottom = {start+i:x[start+i] for i in fixed}
            if title == 'bare':
                bare = x.copy()
            if title.endswith('-loaded'):
                cargo.append(sorted(set(x)-tool))
            if '-leaves-' in title and title.startswith('clearing-'):
                tip = max(x)-5
                h, = [i for i in x if i<tip and symbols[i]=='H'
                      and np.linalg.norm(x[i]-x[tip]) < LONGEST['CH']]
                taken.add(h)
            if title.endswith('-closing-rest'):
                self.assertEqual(set(bare) | {i for gas in cargo for i in gas[:2]}, set(x))
                for i,p in bottom.items():
                    np.testing.assert_array_equal(x[i],p)
                ideal = bare.copy()
                for gas, site in zip(cargo, (0,2,1)):
                    for i,end in zip(gas, (1,0)):
                        ideal[i] = place((2*site-2+end,0,1))
                names = [symbols[i] for i in x]
                target = network(names,np.array([ideal[i] for i in x]),cell)
                self.assertEqual(network(names,np.array(list(x.values())),cell),target)
            if title.endswith('-empty-again'):
                self.assertEqual(tool,set(x))
                self.assertEqual(cage,bonds([a for a,_ in atoms],np.array(list(x.values()))))
                returned.append(title)
        self.assertEqual(len(taken),len(ROW))
        self.assertEqual(len(cargo),len(returned))
        self.assertEqual(title,'3-empty-again')

    def test_held_ends(self):
        # The middle atom of two identical springs rests halfway between the grips.
        x = np.array([[[0., 0., 0.], [.7, .3, .1], [3., 0., 0.]]])
        ends = x[:, ::2].copy()

        def push(y, worst):
            np.testing.assert_array_equal(y[:, ::2], ends)
            f = np.zeros_like(y)
            f[:, 1] = (ends - y[:, 1:2]).sum(axis=1)
            return f, {}

        result, _, _ = relax_tool(x, push, np.array([False, True, False]), 50, 1e-7)
        np.testing.assert_allclose(result[:, 1], ends.mean(axis=1), atol=1e-7)

    def test_periodic_repeat(self):
        names, target, _, index, cell = slab(12, True)
        _, x, *_ = slab(8, True)
        np.testing.assert_allclose(extend(x), target, atol=1e-12)
        links = network(names, target, cell)
        for site, i in index.items():
            # The bare row has three neighbours, including across the seam.
            self.assertEqual(sum(i in link for link in links), 4 - (site[1:] == (0, 1)))

    def test_link_hydrogens(self):
        _, x, _, idx, cell = slab(8, True)
        for depth in range(3):
            sites = shell(depth)
            if depth:
                self.assertTrue(all(o in sites for s in shell(depth-1)
                                    for o in neighbours(s) if o[2] <= 1))
            atoms, core, row = cluster(8, x, depth)
            self.assertEqual({sites[i] for i in core}, CORE)
            elements, pos = zip(*atoms)
            graph = bonds(elements, np.array(pos))
            for i, atom in enumerate(elements):
                self.assertEqual(sum(i in link for link in graph), 1 if atom == 'H' else 4-(i < row))
            # Move the entire unit cell. A cut must not depend on the choice of image.
            shifted, *_ = cluster(8, x + cell[0], depth)
            np.testing.assert_allclose(pos, [r for _, r in shifted], atol=1e-12)

    def test_wait(self):
        for temperature in (318.15, 348.15):
            ceiling = limits(temperature)
            self.assertAlmostEqual(np.exp(-rate(ceiling, temperature)*AVAILABLE)/MISS, 1.)
            # Two equal irreversible changes take longer than one.
            hills = np.array([ceiling, ceiling, np.inf, np.inf])
            fast, central, slow = waits(hills, temperature)
            self.assertLess(fast[0], central[0])
            self.assertLess(central[0], slow[0])
            self.assertGreater(central[0], AVAILABLE)
            # Independent integration with returns, including returns from the final state.
            hills = np.array([ceiling, ceiling, ceiling, 2*ceiling+.1])
            a, b, r, s = [rate(v, temperature) for v in hills]
            q = np.array([[-a, a, 0], [r, -r-b, b], [0, s, -s]])
            t = list(waits(hills, temperature))[1][0]
            self.assertAlmostEqual(expm(t*q)[0, :2].sum()/MISS, 1.)


if __name__ == "__main__":
    unittest.main()
