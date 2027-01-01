"""Clear, grow and cover a five-pair row. python one_row.py OUT [--small] [--reverse] [--seeded]."""

import numpy as np
from scipy.optimize import minimize
from scipy.spatial.distance import cdist
from scipy.spatial.transform import Rotation

from two_rounds import CUBE, LONGEST, Rounds, chain, frame, neighbours, norm, place, run, towards, unit

ROW = chain(0, 1)
UP = np.array([0.,0.,1.])


def aimed():
    """Translate the stalled pose as in the 2026 review (physics2/atoms/neighbor.py).
    Minimize travel and misalignment, keeping 2.3 Å clear and 3.4 Å from bare C10.
    """
    names, x = frame("taker_pose","stall")
    # H53 left with the preceding taker, so the row of H55 is 54.
    hand = x[-6:]
    h = x[54]
    r = hand[0]-h
    others = np.delete(x[:-6],54,axis=0)
    target = 1.70*unit(h-x[12])
    answer = minimize(lambda v:v@v+3*norm(v+r-target)**2,[.45,-.05,-.25],method="SLSQP",constraints=[
        dict(type="eq",fun=lambda v:norm(v+r)-norm(target)),
        dict(type="ineq",fun=lambda v:cdist(hand+v,others).min()-2.30),
        dict(type="ineq",fun=lambda v:norm(hand[0]+v-x[10])-3.40)])
    if not answer.success:
        raise RuntimeError(answer.message)
    return names[-6:],hand+answer.x


class Row(Rounds):
    GAPS = ROW
    ORDER = (-1,1,3,0,2)

    def transfer(self, stage, arm, grip, h, donor, acceptor, moves):
        """Only the grip moves. Test ownership and separation again after lifting."""
        atoms = self.piece+arm
        start = self.x[grip]
        def move(z, direction):
            self.x[grip] = start+z*UP
            self.snapshot(f"{stage}-{direction}-{z:.2f}",atoms,self.fixed.union(grip))
            owners = [i for i in atoms if self.names[i]!='H' and self.d(i,h)<LONGEST['CH']]
            print("H",h,owners,"from/to",donor,acceptor,self.d(donor,h),self.d(acceptor,h),flush=True)
            if set(owners)-{donor,acceptor}:
                raise RuntimeError(f"H{h} went to {owners}")
            for i in arm:
                if i==h:
                    continue
                for j in self.piece:
                    if j!=h and self.d(i,j)<LONGEST[''.join(sorted((self.names[i],self.names[j])))]:
                        raise RuntimeError(f"Arm stuck at {i}-{j}")
            return owners
        for z in moves:
            if move(z,'at')==[acceptor]:
                break
        else:
            raise RuntimeError(f"H{h} stayed behind")
        for dz in (.5,1.,1.6):
            z += dz
            if move(z,'leaves')!=[acceptor]:
                raise RuntimeError(f"H{h} lost on withdrawal")
        if self.d(donor,h)<2.:
            raise RuntimeError("Incomplete withdrawal")

    def clear(self):
        names, tip = aimed()
        # The far side faces bare carbons. Point the methyl axis straight up there.
        axis = unit(tip[3:].mean(0)-tip[2])
        vertical = (tip-tip[2])@towards(axis,UP)+[0,3*CUBE/4-.65,2.45+norm(tip[2]-tip[0])]
        for s in sorted(ROW,key=lambda t:(t[0]%2,t[0])):
            i = s[0]
            foot = self.site[i,i%2,0]
            h, = [j for j in self.piece if self.names[j]=='H' and self.d(j,foot)<LONGEST['CH'] and self.x[j,2]>self.x[foot,2]+.3]
            if self.parents.pop(h) != foot:
                raise RuntimeError("Unexpected donor")
            p = vertical if i%2 else tip
            arm = self.add(names,p+[place(s)[0],0,1.8])
            self.transfer(f"clearing-{i+3}",arm,arm[2:],h,foot,arm[0],(0.,-1.2,-1.6,-1.8,-1.95,-2.1,-2.25,-2.4))
            self.piece.remove(h)
        self.snapshot("bare",self.piece,self.fixed)
        self.export()

    def cover(self):
        names, x = frame("onto_diamond","gives")
        ids = [65,61,62,63,64,*range(66,72)]
        giver = x[ids]-x[65]
        row = sorted(ROW)
        # Visit the last gap first. Save the extra end caps for last.
        priority = [s for p in reversed(self.order) for s in row if s[0]//2==p]
        priority += [s for s in row if s not in priority]
        targets = [(s,next(o for o in neighbours(s) if o[2]==2)) for s in priority]
        for end in (row[0],row[-1]):
            if self.site[end] not in self.parents.values():
                targets.append((end,next(o for o in neighbours(end) if o[2]==1 and o not in ROW)))
        for n,(s,o) in enumerate(targets):
            c = self.site[s]
            direction = unit(place(o)-place(s))
            axis = giver @ towards(unit(giver[1]),direction)
            # Pick the azimuth with most room at contact, then back off.
            def pose(angle):
                return Rotation.from_rotvec(angle*direction).apply(axis)+self.x[c]+1.9*direction
            p = max(map(pose,np.arange(0,2*np.pi,.1)),key=lambda y:cdist(y[1:],self.x[self.piece]).min())
            arm = self.add([names[i] for i in ids],p+1.8*UP)
            grip = arm[3:8]
            self.transfer(f"covering-{n+1}",arm,grip,arm[0],arm[1],c,np.arange(0,-3.1,-.25))
            self.piece.append(arm[0])
            self.parents[arm[0]] = c
        self.snapshot("covered",self.piece,self.fixed)

    def grow(self):
        self.snapshot("begin", self.TOOL)
        self.snapshot("groove",self.piece,self.fixed)
        if self.GAPS==ROW:
            self.clear()
        for turn in range(len(self.order)):
            self.land(turn)
        self.cover()
        self.export()


class Seeded(Row):
    GAPS = Rounds.GAPS
    ORDER = Rounds.ORDER


if __name__ == "__main__":
    run(Row,Seeded)
