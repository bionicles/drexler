"""Reproduce the two inputs to mill::groove_cost. See ../data/pocket.txt.

python pocket.py              # energy of the loaded groove
python pocket.py cut [cc]     # nearest contact alone
python pocket.py volume       # room for the guest to move and turn
"""

import sys
from pathlib import Path

import numpy as np
from ase import Atoms
from ase.io import read
from scipy.constants import physical_constants
from scipy.stats import qmc

# CODATA via SciPy, https://physics.nist.gov/cuu/Constants/
BOHR = physical_constants["Bohr radius"][0] * 1e10
EV = physical_constants["Hartree energy in eV"][0]


def binding(atoms, cut, coupled):
    """Use the basis of the whole system even for the separate parts.
    Boys & Bernardi (1970), https://doi.org/10.1080/00268977000101561.
    """
    from dftd4.interface import DampingParam, DispersionModel
    from pyscf import cc, dft, gto, scf

    if cut:
        # Keep the nearest CH2. Cap both severed bonds along their axes.
        centre = atoms.positions[7]
        bonds = atoms.positions[:2] - centre
        caps = centre + 1.09 * bonds / np.linalg.norm(bonds, axis=1)[:, None]
        atoms = atoms[[7, 20, 21]] + Atoms("HH", positions=caps) + atoms[-4:]

    totals = []
    guest = np.arange(len(atoms)) >= len(atoms) - 4
    for real in [np.ones_like(guest), ~guest, guest]:
        sites = [(a.symbol if keep else "ghost-" + a.symbol, a.position) for a, keep in zip(atoms, real)]
        mol = gto.M(atom=sites, basis="aug-cc-pvdz" if coupled else "def2-svp", max_memory=2900, verbose=3)
        part = atoms[real]
        if coupled:
            # Raghavachari et al. (1989), https://doi.org/10.1016/S0009-2614(89)87395-6.
            mf = scf.RHF(mol).run()
            corr = cc.CCSD(mf, frozen=int(sum(part.numbers == 6))).run()
            assert corr.converged
            terms = [mf.e_tot, corr.e_corr, corr.ccsd_t()]
        else:
            # Furness et al. (2020), https://doi.org/10.1021/acs.jpclett.0c02405.
            # Caldeweyher et al. (2019), https://doi.org/10.1063/1.5090222.
            mf = dft.RKS(mol, xc="r2scan").density_fit(auxbasis="def2-universal-jfit")
            if cut:
                mf.with_df.build()
            if not totals:
                # Same integration points for the three calculations.
                coarse, fine = dft.gen_grid.Grids(mol), dft.gen_grid.Grids(mol)
                coarse.level, fine.level = 0, 1
                coarse.build()
                fine.build()
            mf.grids = coarse
            mf.conv_tol = 1e-7
            mf.kernel()
            mf.grids = fine
            energy = mf.energy_tot(dm=mf.make_rdm1())
            d4 = DispersionModel(part.numbers, part.positions / BOHR)
            dispersion = d4.get_dispersion(DampingParam(method="r2scan"), grad=False)["energy"]
            terms = [mf.e_tot, energy - mf.e_tot, float(dispersion)]
        assert mf.converged
        print(part.get_chemical_formula(), *terms, flush=True)
        totals.append(np.array(terms))
    grip = (totals[1] + totals[2] - totals[0]) * EV
    print("grip eV", grip, grip.sum())


def energy(atoms):
    # Bannwarth et al. (2019), https://doi.org/10.1021/acs.jctc.8b01176.
    from tblite.interface import Calculator

    model = Calculator("GFN2-xTB", atoms.numbers, atoms.positions / BOHR)
    model.set("verbosity", 0)
    model.set("accuracy", 0.1)
    model.set("max-iter", 400)
    return float(model.singlepoint().get("energy")) * EV


def volume(atoms):
    """Average over a 2 Å cube and uniform directions of the guest axis.
    Lee, Poloni & Kim (2016), https://doi.org/10.1002/jcc.24506.
    """
    from scipy.constants import Boltzmann, electron_volt

    wall, gas = atoms[:-4], atoms[-4:]
    centre = gas.get_center_of_mass()
    zero = energy(atoms)
    print("GFN2 grip in eV", energy(wall) + energy(gas) - zero)
    # End for end gives the same molecule. Split a hemisphere into
    # tilts that shift an end by at most 0.5 Å and the remaining tilts.
    radius = max(np.linalg.norm(gas.positions - centre, axis=1))
    aimed = np.sqrt(1 - (0.5 / radius) ** 2)
    kt = Boltzmann / electron_volt * np.array([318.15, 348.15])  # mill::MILLS_AT
    total = np.zeros_like(kt)
    for low, high in [(aimed, 1), (0, aimed)]:
        changes = []
        for *point, tilt, turn in qmc.Sobol(5, seed=37).random_base2(7):
            y = low + tilt * (high - low)
            x, z = np.sqrt(1 - y * y) * np.array([np.sin(2 * np.pi * turn), np.cos(2 * np.pi * turn)])
            pose = gas.copy()
            pose.rotate("y", [x, y, z], center=centre)
            pose.translate(2 * np.array(point) - 1)
            changes.append(energy(wall + pose) - zero)
        total += 2**3 * (high - low) * np.exp(-np.array(changes)[:, None] / kt).mean(axis=0)
        print("Aimed" if low else "All", "effective volumes in Å³", total)


if __name__ == "__main__":
    pocket = read(Path(__file__).resolve().parents[1] / "data/pocket.xyz")
    if "volume" in sys.argv:
        volume(pocket)
    else:
        binding(pocket, "cut" in sys.argv or "cc" in sys.argv, "cc" in sys.argv)
