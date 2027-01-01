"""Run with python -m unittest test_row in this folder. No electronic solver needed for the tests."""
import unittest

import numpy as np
from scipy.linalg import expm
from scipy.optimize import check_grad
from scipy.spatial.distance import pdist

from one_row import ROW, aimed
from pictures import pictures
from row_edge import slab
from row_rates import late, wait
from row_shapes import restraint
from two_rounds import CH, CUBE, Rounds, bonds, diamond, frame, neighbours, norm, place


class Surface(unittest.TestCase):
    def test_tetrahedra(self):
        for i in (0,1):
            for z in range(-4,3):
                site = i,1,z
                around = list(neighbours(site))
                self.assertTrue(all(site in neighbours(other) for other in around))
                v = np.array([place(other)-place(site) for other in around])
                # In a cubic crystal the four neighbours occupy alternate corners of half a cube.
                np.testing.assert_allclose(v@v.T,(4*np.eye(4)-1)*(CUBE/4)**2)

    def test_edge(self):
        for gaps in (ROW,Rounds.GAPS):
            names,x,held = diamond(gaps)
            self.assertTrue(all(names[i]=="C" for i in np.flatnonzero(held)))
            for periodic in (True,False):
                n,x,fixed,idx,cell = slab(10,periodic,gaps,gaps==ROW,3)
                self.assertGreaterEqual(pdist(x).min(),CH-1e-8)
                self.assertTrue(all(n[i]=="C" for i in fixed))
                self.assertFalse(any(idx.get(s) in fixed for s in idx if s[2]>-3))
                if periodic and gaps == ROW:
                    delta = x[:,None]-x[None]
                    delta -= np.rint(delta/np.diag(cell))*np.diag(cell)
                    d = np.linalg.norm(delta,axis=-1)
                    self.assertTrue(np.all((d<1.8).sum(axis=1)==np.array([5 if a=="C" else 2 for a in n])))

    def test_shift(self):
        _,x = frame("taker_pose","stall")
        _,p = aimed()
        np.testing.assert_allclose(pdist(p),pdist(x[-6:]))
        self.assertLess(norm(p[0]-x[54]),norm(x[-6]-x[54]))
        self.assertGreater(norm(p[0]-x[10]),norm(x[-6]-x[10]))

    def ledger(self,film):
        seen={}
        for title,_,_,atoms in pictures(film):
            active={int(p[3]):(n,np.array(p[:3])) for n,p in atoms}
            self.assertEqual(len(active),len(atoms),title)
            for i,(element,_) in active.items():
                if i in seen:
                    self.assertEqual(element,seen[i][0],title)
            seen.update(active)
            yield title,active,seen

    def test_landings(self):
        names,x,_,idx,_ = slab(10,centre=3,gaps=Rounds.GAPS)
        ids = {s:i+69 for s,i in idx.items()}
        expected = {(i+69,j+69) for i,j in bonds(names,x)}
        for turn,p in enumerate(Rounds.ORDER):
            ids[2*p,0,1]=38+4*turn
            ids[2*p+1,0,1]=37+4*turn
        for site in Rounds.GAPS:
            for other in neighbours(site):
                if other in ids:
                    expected.add(tuple(sorted([ids[site],ids[other]])))
        first={}
        order=[s for p in reversed(Rounds.ORDER) for s in sorted(ROW) if s[0]//2==p]+sorted(ROW-Rounds.GAPS)
        covered={}
        for title,a,seen in self.ledger("whole_row"):
            if title=="begin":
                tool = bonds(*frame("whole_row",title))
            if "landing-" in title:
                self.assertEqual(first.setdefault(title[0],list(a)),list(a))
            if "empty-again" in title:
                self.assertEqual(tool,bonds(*frame("whole_row",title)))
            if title=="2-closing-42-free":
                end = a
            if title.startswith("covering"):
                for i,j in expected:
                    self.assertLess(norm(a[i][1]-a[j][1]),1.75,title)
                if "leaves" in title:
                    site=order[int(title.split("-")[1])-1]
                    h=max(a)-10
                    c=ids[site]
                    self.assertLess(norm(a[h][1]-a[c][1]),1.2)
                    self.assertGreater(norm(a[h][1]-a[h+1][1]),1.5)
                    covered[c]=h
            if title=="covered":
                self.assertEqual(set(covered),{ids[site] for site in ROW})
                self.assertEqual(set(a),set(end)|set(covered.values()))
                expected.update(covered.items())
                end=a
        sequence=list(end)
        elements,xyz=zip(*end.values())
        actual={tuple(sorted([sequence[i],sequence[j]])) for i,j in bonds(elements,np.array(xyz))}
        self.assertEqual(expected,actual)
        self.assertEqual(set(seen),set(range(len(seen))))
        for k in range(4):
            h=39+4*(k//2)+k%2
            self.assertLess(norm(seen[h][1]-seen[45+6*k][1]),CH)

    def test_clearing(self):
        # Infer each transfer from the atom missing at the next visit.
        visits={}
        for title,a,seen in self.ledger("clearing"):
            if title=="groove":
                groove=set(a)
            if title.startswith("clearing"):
                visits[title.split("-")[1]]=a
        piece=groove.copy()
        for visit in visits.values():
            tip=min(set(visit)-groove)
            taken=[i for i in piece if visit[i][0]=="H" and norm(visit[i][1]-visit[tip][1])<CH]
            self.assertEqual(len(taken),1)
            piece.remove(taken[0])
        self.assertEqual(len(visits),len(ROW))
        self.assertEqual(set(a),piece)
        for i in piece:
            if a[i][0]=="C":
                continue
            nearest=min((j for j in piece if a[j][0]=="C"),key=lambda j:norm(a[i][1]-a[j][1]))
            self.assertLess(norm(a[i][1]-a[nearest][1]),1.2)

    def test_scan_force(self):
        def value(v):
            g = np.zeros((3,3))
            e = restraint(v.reshape(3,3),g,[(0,1),(0,2)],.2)
            np.testing.assert_allclose(g.sum(0),0,atol=1e-12)
            return e,g.ravel()
        self.assertLess(check_grad(lambda x:value(x)[0],lambda x:value(x)[1],np.arange(9.)/4),1e-5)

    def test_wait(self):
        for rates in [(1,1,0,0),(2,5,1,.1),(3,2,1,10)]:
            a,b,r,s = rates
            m = np.array([[-a,r,0],[a,-r-b,s],[0,b,-s]])
            for t in (.01,1.,20.):
                self.assertAlmostEqual(late(t,*rates),1-expm(t*m)[2,0])
            self.assertAlmostEqual(late(np.inf,*rates),1-expm(100*m)[2,0])
            duration = wait(rates,.1)
            if np.isfinite(duration):
                self.assertAlmostEqual(expm(duration*m)[2,0],.9)
            else:
                self.assertLess(expm(100*m)[2,0],.9)


if __name__ == "__main__":
    unittest.main()
