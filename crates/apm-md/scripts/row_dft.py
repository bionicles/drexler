"""Electronic energies at fixed pictures of a row, with opposite initial spins.

python row_dft.py OUT [--seed DIR] [--hybrid] [--tags f0 w15 w17 f2 f3 f4]
Seeds are unrestricted density matrices in the same basis, one TAG.npy per picture.
"""

import argparse
import json
from pathlib import Path

import numpy as np
from pyscf import dft, gto

from pictures import pictures


def calculate(tag, atoms, dm, hybrid, core=(3,4,5,6,12,21), row=8, checkpoint=None):
    # Same cut and basis as physics2/atoms/bs.py. The two feet and the four
    # carbons switching partners have extra orbitals that can bend toward a bond.
    basis = {'C1':'6-31g*','C':'6-31g','H':'sto-3g'}
    if any(element == 'Ge' for element, _ in atoms):
        # Weigend and Ahlrichs 2005, doi:10.1039/B508541A.
        basis['Ge'] = 'def2-svp'
    molecule = gto.M(atom=[(element+'1' if i in core else element, p[:3]) for i,(element,p) in enumerate(atoms)],
                     basis=basis,spin=0,verbose=0,max_memory=3500)
    # Furness et al. 2020, doi:10.1021/acs.jpclett.0c02405.
    # Mardirossian & Head-Gordon 2016, doi:10.1063/1.4952647.
    calc = dft.UKS(molecule).density_fit(auxbasis="def2-universal-jkfit" if hybrid else "weigend")
    calc.xc = "wb97m_v" if hybrid else "r2scan"
    calc.grids.level = calc.nlcgrids.level = 0
    calc.conv_tol,calc.conv_tol_grad = 8.e-6,.002
    calc.level_shift,calc.diis_space = .15,10
    if 'Ge' in basis:
        # The approaching tip can change orbital occupations on an extra
        # undamped step. Require a tighter stationary solution before that step.
        target = 1.e-4 if dm is None else 5.e-6

        def settled(info):
            change = abs(info['e_tot'] - info['last_hf_e'])
            gradient = info['norm_gorb']
            if info['scf_conv']:
                print(tag, "unshifted", change, gradient, flush=True)
                return change < calc.conv_tol and gradient < calc.conv_tol_grad
            return change < 1.e-7 and gradient < target

        calc.check_convergence = settled
        calc.max_cycle = 120
    if dm is None:
        dm = calc.get_init_guess()
        for i,(_,_,p,q) in enumerate(molecule.aoslice_by_atom()[:row]):
            for spin in (0,1):
                dm[spin,p:q,p:q] *= 1+(-1)**(spin+i)/molecule.atom_charge(i)
    def progress(info):
        print(tag, info["cycle"],info["e_tot"],info["norm_gorb"],flush=True)
        if checkpoint:
            np.save(checkpoint, info["dm"])
    calc.callback = progress
    calc.kernel(dm)
    if not calc.converged and 'Ge' in basis:
        target = 5.e-6
        calc.level_shift = .3
        calc.kernel(calc.make_rdm1())
    if not calc.converged:
        raise RuntimeError(f"{tag} did not converge")
    return calc.make_rdm1(),dict(method=calc.xc,tag=tag,total=calc.e_tot,spin2=float(calc.spin_square()[0]))


def cuts(turn,length):
    """Select two supporting chains and the growing row from the two-gap film.
    Cap severed bonds along the actual outgoing direction. Leave all open sites open.
    """
    from row_edge import slab
    from two_rounds import CH,Rounds,place,norm,neighbours,unit
    names,ideal,fixed,idx,_=slab(10,gaps=Rounds.GAPS,centre=3)
    allsites={s:69+i for s,i in idx.items()}
    allsites.update({(0,0,1):38,(1,0,1):37})
    if turn==2:allsites.update({(4,0,1):42,(5,0,1):41})
    origin=-2 if turn==1 else 8-length
    sites=[(i,j,l) for j,l in [(0,1),(0,0),(1,0)] for i in range(origin,origin+length) if (i,j,l) in allsites]
    target=0 if turn==1 else 4
    core=[sites.index(s) for s in [(target+k,0,1) for k in (-1,0,1,2)]+[(target,0,0),(target+1,1,0)]]
    row = sum(s[2]==1 for s in sites)
    for t,number,_,a in pictures('whole_row'):
        if not t.startswith(f'{turn}-closing-'):continue
        at={int(p[3]):np.array(p[:3]) for n,p in a}
        x=[at[allsites[s]] for s in sites]
        for s in sites:
            here=at[allsites[s]]
            for o in neighbours(s):
                if o in sites or o[2]==2 or (o[2]==1 and o[1]==0 and -2<=o[0]<8 and o not in allsites):continue
                if o in allsites:
                    v=at[allsites[o]]-here
                else:
                    v=place(o)-place(s)
                    nearest=min((j for j in at if j>=69 and names[j-69]=='H'), key=lambda j:norm(at[j]-here-CH*unit(v)))
                    if norm(at[nearest]-here)<1.3:v=at[nearest]-here
                x.append(here+CH*unit(v))
        atoms = [("C" if i<len(sites) else "H",v) for i,v in enumerate(x)]
        yield number,(atoms,core,row)


def run(out, seed, hybrid, tags, turn, length):
    out.mkdir(exist_ok=True,parents=True)
    if turn:
        frames = dict(cuts(turn,length))
    else:
        frames = {t:(atoms,(3,4,5,6,12,21),8) for t,_,_,atoms in pictures('row_closing')}
    dm = None
    for tag in tags:
        target = out/f"{tag}.json"
        if target.exists():
            if json.loads(target.read_text())["method"] != ("wb97m_v" if hybrid else "r2scan"):
                raise ValueError("Use a different directory for each method")
            dm = np.load(out/f"{tag}.npy")
            continue
        if seed:
            dm = np.load(seed/f"{tag}.npy")
        atoms, core, n = frames[tag]
        dm, row = calculate(tag, atoms, dm, hybrid, core, n)
        np.save(out/f"{tag}.npy",dm)
        target.write_text(json.dumps(row)+"\n")
        print(row,flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out",type=Path)
    parser.add_argument("--turn",type=int,choices=(1,2))
    parser.add_argument("--length",type=int,choices=(8,10),default=10)
    parser.add_argument("--seed",type=Path)
    parser.add_argument("--hybrid",action="store_true")
    parser.add_argument("--tags",nargs="+",default="f0 w15 w17 f2 f3 f4".split())
    run(**vars(parser.parse_args()))
