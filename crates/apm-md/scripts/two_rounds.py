"""Drive one tool twice on the same piece. python two_rounds.py OUT [--small] [--reverse]

Coordinates are in Å. GFN2 gives trial shapes. Energies in the checkpoints belong
to the active atoms alone. Never difference them across a change of atoms.
"""
from pathlib import Path

import numpy as np

from pictures import pictures

# Hom, Kiszenik & Post (1975), doi:10.1107/S0021889875010965, Å.
CUBE = round(3.566986, 3)
ALONG, ACROSS, LAYER = CUBE / 2**0.5, CUBE, CUBE / 8**0.5
CH = 1.09
norm = lambda v: float(np.linalg.norm(v))
unit = lambda v: v / np.linalg.norm(v)


# A site of the piece: number along the row (half a pair each), chain across, layer. In odd layers, chains lie between those of even ones.
def place(site):
    i, j, layer = site
    even = i % 2 == 0
    y = (0.0 if even else -CUBE / 4) if layer % 2 == 0 else (CUBE / 4 if even else CUBE / 2)
    return np.array([i * ALONG / 2, y + j * ACROSS, layer * LAYER])


def neighbours(site):
    i, j, layer = site
    even = i % 2 == 0
    yield from ((i - 1, j, layer), (i + 1, j, layer))
    across = j if even else j + (1 if layer % 2 else -1)
    yield (i, across, layer - 1)
    yield (i, across, layer + 1)


def chain(across, layer):
    """All chains are as long as five pairs, so that no two hydrogens at the ends want the same place."""
    return {(i, across, layer) for i in range(-2, 8)}


def carbons(gaps):
    """The sites of the piece that have a carbon, in order. In the row that grows, some are still missing."""
    return sorted(chain(0, 0) | chain(1, 0) | chain(0, -1) | chain(0, 1) - gaps | chain(-1, 1), key=lambda s: (s[2], s[1], s[0]))


def diamond(gaps, covered=False):
    """Names and places of the piece, and which of its atoms are held. The row that grows is bare: hydrogen on its pairs would be in the way of the
    next ones. So are the `gaps` in it, unless they are still covered."""
    carbon = carbons(gaps)
    names, places, held = [], [], []
    for site in carbon:
        names.append("C")
        places.append(place(site))
        held.append(site[2] < 0 or (site[1] == -1 and site[0] % 2 == 0))
    for site in carbon:
        for other in neighbours(site):
            is_above = other[2] > site[2]
            if other in carbon or other in gaps and not covered or is_above and site in chain(0, 1):
                continue
            way = place(other) - place(site)
            names.append("H")
            places.append(place(site) + CH * unit(way))
            held.append(False)
    return names, np.array(places), np.array(held)


def fit(a, b):
    """The turn and shift that lay the points a on the points b."""
    ca, cb = a.mean(0), b.mean(0)
    u, _, v = np.linalg.svd((a - ca).T @ (b - cb))
    turn = u @ np.diag([1, 1, np.sign(np.linalg.det(u @ v))]) @ v
    return lambda x: (x - ca) @ turn + cb


def towards(a, b):
    """The shortest turn that takes the direction a to b, for rows of places."""
    v, c = np.cross(a, b), a @ b
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return (np.eye(3) + k + k @ k / (1 + c)).T


LONGEST = {"CC": 1.75, "CH": 1.3, "CGe": 2.3, "GeGe": 2.75, "GeH": 1.75, "HH": 0.95}


def bonds(names, x):
    far = np.linalg.norm(x[:, None] - x[None], axis=-1)
    return {(i, j) for i in range(len(x)) for j in range(i + 1, len(x)) if far[i, j] < LONGEST["".join(sorted((names[i], names[j])))]}



def frame(name, title):
    atoms = next(a for w, _, _, a in pictures(name) if w == title)
    return [n for n, _ in atoms], np.array([r[:3] for _, r in atoms])


class Rounds:
    """Atom numbers never change. The active set changes only after withdrawal."""
    TOOL = list(range(37))
    ORDER = (0, 2)
    GAPS = {(2*p+n,0,1) for p in (0,2) for n in (0,1)}

    def __init__(self, out, deep=True, reverse=False, left_first=False):
        self.left_first = left_first
        self.out = Path(out)
        self.out.mkdir(exist_ok=True, parents=True)
        self.order = list(self.ORDER)
        if reverse:
            self.order[-2:] = reversed(self.order[-2:])
        count = len(self.order)
        self.names, empty = frame("two_rounds", "begin")
        self.landed = frame("whole_round", "landing-3.0-above")[1][:39]
        up = unit(empty[2:].mean(0)-empty[:2].mean(0))
        high = empty @ up
        self.top = np.where(high > high.max()-1.3)[0].tolist()
        self.names += list("CCHH"*count + "CCCHHH"*(2*count))
        offset = len(self.names)
        covered = count > 2
        if deep:
            from row_edge import slab
            names, x, fixed, sites, _ = slab(10, centre=3, gaps=self.GAPS, covered=covered)
        else:
            names, x, held = diamond(self.GAPS, covered)
            fixed, sites = np.flatnonzero(held), carbons(self.GAPS)
        self.names += names
        self.x = np.zeros((len(self.names),3))
        self.x[self.TOOL] = empty
        self.x[offset:] = x
        self.piece = list(range(offset,len(self.names)))
        self.site = {s:offset+i for i,s in enumerate(sites)}
        self.fixed = {offset+int(i) for i in fixed}
        self.parents = {i:min(self.site.values(),key=lambda c:self.d(i,c)) for i in self.piece if self.names[i]=="H"}
        self.empty = bonds(self.names[:37],empty)
        self.step = 0
        self.group = None

    def add(self, names, x):
        ids = list(range(len(self.names),len(self.names)+len(names)))
        self.names.extend(names)
        self.x = np.vstack([self.x,x])
        return ids

    def d(self,i,j):
        return norm(self.x[i]-self.x[j])

    def snapshot(self, title, ids, fixed=None, scan=None):
        """Each file holds one accepted picture. Replay from full precision on restart."""
        from row_shapes import Relax, restraint
        path = self.out/f"{self.step:04d}.npz"
        x = self.x[ids]
        group = (tuple(ids), frozenset(fixed or ()))
        if path.exists():
            with np.load(path) as p:
                if str(p['title']) != title or not np.array_equal(p['ids'],ids) or not np.allclose(x,p['start'],atol=1e-8):
                    raise ValueError(f"Different input at {path}. Choose a fresh directory.")
                self.x[ids] = p['x']
        else:
            energy, residual = None, None
            if fixed is not None:
                if group != self.group:
                    self.model = Relax([self.names[i] for i in ids],x,{k for k,i in enumerate(ids) if i in fixed})
                    self.group = group
                bias = None
                if scan:
                    distances, target = scan
                    if any(self.names[i] != 'C' for edge in distances for i in edge):
                        raise ValueError("Only carbon closures can be scanned")
                    local = [(ids.index(i),ids.index(j)) for i,j in distances]
                    bias = lambda y,g: restraint(y,g,local,target)
                energy = self.model.run(x,bias)
                residual = self.model.residual
            np.savez(path, title=title, ids=ids, x=x, start=self.x[ids], names=[self.names[i] for i in ids],
                     fixed=sorted(group[1]), energy=np.nan if energy is None else energy, residual=residual or 0.)
            self.x[ids] = x
            print(self.step,title,energy,residual,flush=True)
        self.step += 1
        if fixed is not None:
            for h, c in self.parents.items():
                if h in ids and self.d(h,c)>LONGEST["CH"]:
                    raise RuntimeError(f"H{h} left C{c} during {title}")

    def load(self, turn):
        """Replay the calculated coordinates of the isolated roller and takers.
        Only this subpath uses the stored force-field pictures. No surface enters here.
        """
        source = min(turn,1)
        for title,_,_,atoms in pictures("two_rounds"):
            if title.startswith(f"{source+1}-landing"):
                break
            if not title.startswith(f"{source+1}-"):
                continue
            ids = []
            for element, (*xyz, number) in atoms:
                i = int(number)
                if i>=45:
                    i += 4*(len(self.order)-2)+12*(turn-source)
                elif i>=37:
                    i += 4*(turn-source)
                if element != self.names[i] or i in self.piece:
                    raise ValueError(f"Unexpected atom {i}")
                ids.append(i)
                self.x[i] = xyz
            self.snapshot(str(turn+1)+title[1:],ids)
        return [37+4*turn,38+4*turn]

    def press(self, turn):
        for z in (3.,2.,1.3,.8,.4,.1,-.2,-.5,-.8,-1.,-1.2,-1.4,-1.6):
            dx,dy = (0.,0.)
            if len(self.order)==2 and (self.order[turn]==2 or turn):
                dx,dy = {1.3:(-ALONG/4,0),.8:(-ALONG/4,0),.4:(-.4,-.25),.1:(-.25,-.4),-.2:(-.15,-.4),-.5:(0,-.25)}.get(z,(0.,0.))
            yield z, dx, dy

    def grip(self, turn, z, pose):
        return pose

    def lift(self, turn, z, right):
        return max(right)<LONGEST['CC'] or (z<=-1 and sum(d<LONGEST["CC"] for d in right)>=2)

    def land(self, turn):
        pair = self.load(turn)
        which = self.order[turn]
        sites = [(2*which+n,0,1) for n in (1,0)]
        feet = [self.site[i,i%2,0] for i,_,_ in sites]
        beside = [self.site.get((i+(1 if i%2 else -1),0,1)) for i,_,_ in sites]
        loaded = self.TOOL+pair
        atoms = loaded+self.piece
        fixed = self.fixed.union(self.top)
        anchor = self.landed[self.top]+[which*ALONG,0,0]
        if len(self.order)>2:
            # Aim both ends at once along the full row.
            # Set the handle by a rigid turn of the freely hanging tip.
            tip = frame("whole_row", "1-landing-at-3.00")[1][:39]
            targets = np.array([place(s) for s in sites])
            rotation = towards(unit(tip[37]-tip[38]),unit(targets[0]-targets[1]))
            anchor = (tip[self.top]-tip[37:].mean(0))@rotation + targets.mean(0)+[0,0,3.]
        def goal(z):
            return anchor+[0,0,z-3.]
        self.x[loaded] = fit(self.x[self.top],goal(3.))(self.x[loaded])

        def drive(z,mode,dx=0.,dy=0.):
            self.x[self.top] = self.grip(turn, z, goal(z))+[dx,dy,0]
            self.snapshot(f"{turn+1}-landing-{mode}-{z:.2f}", atoms, fixed)
            distances = [self.d(c,i) for group in (feet,beside) for c,i in zip(pair,group) if i is not None]
            print("right",np.round(distances,2),"Ge",np.round([self.d(c,g) for c in pair for g in (0,1)],2),flush=True)
            for c,other in zip(pair, reversed(beside)):
                if other is not None and self.d(c,other)<LONGEST["CC"]:
                    raise RuntimeError(f"Wrong neighbour {c}-{other}")
            return distances

        for z,dx,dy in self.press(turn):
            right = drive(z,"at",dx,dy)
            if self.lift(turn, z, right):
                break
        for delta in (.3,.3,.4,.5,.6,.8,1.,1.,1.2):
            z += delta
            drive(z,"up")
        if min(self.d(c,g) for c in pair for g in (0,1)) < 3 or min(right)>LONGEST['CC']:
            raise RuntimeError("Pair failed to release")
        self.piece.extend(pair)
        self.site.update(zip(sites,pair))
        self.snapshot(f"{turn+1}-closing-rest",self.piece,self.fixed)
        changes = list(zip(pair,feet,beside))
        if self.left_first:
            changes.reverse()
        for c,f,b in changes:
            if self.d(c,f) >= LONGEST['CC']:
                # At an end, one carbon may have taken both supports.
                if b is None:
                    b = next(i for i in pair if i != c)
                self.close(turn,c,f,b)
        if max(self.d(c,i) for group in (feet,beside) for c,i in zip(pair,group) if i is not None) >= LONGEST['CC']:
            raise RuntimeError("Incomplete landing")
        self.snapshot(f"{turn+1}-empty-again",self.TOOL,self.top)
        changed = bonds(self.names[:37],self.x[:37]) ^ self.empty
        if changed:
            raise RuntimeError(f"Tool changed {changed}")

    def close(self, turn, c, foot, neighbour):
        if neighbour is None or self.d(foot,neighbour)>2.:
            raise RuntimeError(f"Unexpected open bond {foot} to {c}")
        edges = [(foot,neighbour),(foot,c)]
        for t in np.arange(-.5,.51,.1):
            self.snapshot(f"{turn+1}-closing-{c}-{t:.2f}",self.piece,self.fixed,(edges,t))
            if self.d(foot,c)<1.7:
                break
        self.snapshot(f"{turn+1}-closing-{c}-free",self.piece,self.fixed)
        if self.d(foot,c)>LONGEST['CC']:
            raise RuntimeError(f"Foot {foot} failed to close")

    def export(self):
        with (self.out/'film.xyz').open('w') as f:
            for k in range(self.step):
                with np.load(self.out/f"{k:04d}.npz") as p:
                    print(len(p["x"]),file=f)
                    print(p["title"],k,file=f)
                    for i,n,r in zip(p["ids"],p["names"],p["x"]):
                        print("%-2s %9.4f %9.4f %9.4f %4d" % (n,*r,i),file=f)

    def grow(self):
        self.snapshot("begin", self.TOOL)
        self.snapshot("groove",self.piece,self.fixed)
        for turn in range(len(self.order)):
            self.land(turn)
        self.export()


def run(cls, seeded=None):
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out")
    parser.add_argument("--small",action="store_true")
    parser.add_argument("--reverse",action="store_true")
    parser.add_argument("--left-first",action="store_true",help="Exchange the left lower bond first")
    if seeded:
        parser.add_argument("--seeded",action="store_true",help="Start with three pairs in place")
    args = parser.parse_args()
    if seeded and args.seeded:
        cls = seeded
    cls(args.out,not args.small,args.reverse,args.left_first).grow()


if __name__ == "__main__":
    run(Rounds)
