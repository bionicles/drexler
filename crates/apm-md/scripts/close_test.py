"""Run with python -m unittest close_test in this folder."""
import unittest

import numpy as np
from scipy.linalg import expm

from close_path import extend, network
from close_slab import CORE, cluster, shell
from close_times import AVAILABLE, MISS, limits, rate, waits
from row_edge import slab
from two_rounds import bonds, neighbours


class Closure(unittest.TestCase):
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
