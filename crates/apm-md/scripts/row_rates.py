"""Conditional rest times for two reversible bond changes. Energies in eV, times in seconds."""

from math import ceil, exp, expm1, inf, sqrt

import numpy as np
from scipy.constants import Boltzmann, elementary_charge, h, physical_constants
from scipy.optimize import brentq

from pictures import ROOT, pictures

# BIPM 2019 and CODATA, https://physics.nist.gov/cuu/Constants/
EV = physical_constants['Hartree energy in eV'][0]


def rate(barrier, temperature):
    # Eyring 1935, doi:10.1063/1.1749604. Treat each electronic rise as a trial free energy.
    thermal = Boltzmann*temperature
    return thermal/h * exp(-barrier*elementary_charge/thermal)


def late(t, a, b, r, s):
    """Open <-> one closed <-> both closed. Forward rates a,b, backward rates r,s.
    With all pairs initially open, the closed fraction starts with zero slope.
    Its two decay rates sum to the trace and multiply to the sum of the principal minors.
    """
    total = a+b+r+s
    product = a*b+a*s+r*s
    fast = (total+sqrt(max(0.,total**2-4*product)))/2
    if t == inf:
        return s*(a+r)/product
    slow = product/fast
    remaining = exp(-slow*t)
    if fast == slow:
        remaining *= 1+slow*t
    else:
        remaining *= 1-slow*expm1(-(fast-slow)*t)/(fast-slow)
    return (s*(a+r)+a*b*remaining)/product


def wait(rates, miss):
    if late(inf,*rates) >= miss:
        return inf
    scale = 1/rates[0]+1/rates[1]
    while late(scale,*rates) > miss:
        scale *= 2
    return scale*brentq(lambda t: late(t*scale,*rates)-miss,0.,1.)


def rises(points, load):
    """Two consecutive exchanges. Include both endpoints in each sampled maximum."""
    e = [EV*energy+load*z*1e-19/elementary_charge for energy,z,rest in points]
    first,mid,last = [i for i,(_,_,rest) in enumerate(points) if rest]
    left,right = max(e[first:mid+1]),max(e[mid:last+1])
    return np.array([left-e[first],right-e[mid],left-e[mid],right-e[last]])


def paths():
    for method in ("bs","triplet","wb97mv"):
        samples=[]
        for tag, _, results, atoms in pictures("row_closing"):
            if method in results:
                z = np.mean([atoms[i][1][2] for i in (4,5)])
                samples.append((results[method],z,tag in ("f0","f2","f4")))
        if sum(rest for _,_,rest in samples)==3:
            yield method,samples
    totals={}
    for line in (ROOT/"crates/apm-md/data/row_energies.txt").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        turn,method,length,k,e,_=line.split()
        totals.setdefault((turn,method,length),{})[k]=float(e)
    for (turn,method,length),values in totals.items():
        samples=[]
        pair = (37,38) if turn=="1" else (41,42)
        for title,k,_,atoms in pictures("whole_row"):
            if k in values:
                assert title.startswith(turn+"-closing-")
                z=np.mean([p[2] for _,p in atoms if p[3] in pair])
                samples.append((values[k],z,title.endswith(("-rest","-free"))))
        if sum(rest for _,_,rest in samples)==3:
            yield f"round {turn} {method} {length} columns",samples


def report(miss, pitch):
    for method,samples in paths():
        for load in (0.,1.):
            hills=rises(samples,load)
            print(method,load,"nN, forward then reverse (eV)",hills)
            for temperature in (348.15,318.15):
                rates = [rate(e,temperature) for e in hills]
                t = wait(rates,miss)
                print(temperature,"K, mean forward times",1/np.array(rates[:2]),"s to budget",t,"pitches",ceil(t/pitch) if t<inf else inf)


if __name__ == "__main__":
    import argparse
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("miss",type=float,help="per-step allowance from apm-core mill.rs")
    p.add_argument("pitch",type=float,help="GAP / PITCH times the beat, seconds")
    report(**vars(p.parse_args()))
