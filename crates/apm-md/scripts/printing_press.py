"""Test a shorter push at sites 0 and 2 on the repeating slab.

Run with tblite and SciPy. See ../data/printing_press.txt.
"""
from io import StringIO

import numpy as np

from close_path import network
from close_row import SlabRelax
from pictures import ROOT, pictures
from row_shapes import BOHR, HARTREE, NN
from two_rounds import ACROSS, ALONG


def stroke(frames, start, out, stop=1.4):
    # Same cell and anchors as close_row.py. Recover them from the first
    # rigid translation and the atoms fixed for the whole approach and lift.
    segment = frames[start:start + 12]
    cell = np.diag([5 * ALONG, 2 * ACROSS, 30.])
    atoms = segment[0][-1]
    names = [el for el, _ in atoms]
    x = np.array([[r[:3] for _, r in a] for _, _, _, a in segment])
    handle = np.flatnonzero(np.linalg.norm(x[0] - x[1] - [0, 0, 1], axis=1) < .001)
    floor = np.flatnonzero(np.ptp(x, axis=0).max(axis=1) == 0)
    assert len(handle) == 8 and min(floor) >= 39
    p = x[1].copy()
    slab = SlabRelax(names, p, set(np.r_[handle, floor]), cell)
    target = network(names, x[5], cell)
    tag = f'press{start}' if stop == 1.4 else f'press{start}b'
    for height in (2., stop, 1.6):
        p[handle] = x[1, handle] + [0, 0, height - 2]
        e = slab.run(p, tol=.01)
        # The external force to hold the handle equals the energy gradient.
        v = slab.result.get("gradient")[handle].sum(0) * NN * HARTREE / BOHR
        norm = np.linalg.norm(v)
        diff = target ^ network(names, p, cell)
        print(start, height, norm, "nN, changed contacts", diff, flush=True)
        print(len(p), file=out)
        print(f"{tag} {height} eV={e:.5f} fx={v[0]:.5f} fy={v[1]:.5f} fz={v[2]:.5f} nN={norm} free={slab.residual}", file=out)
        for (name, r), xyz in zip(atoms, p):
            print(name, *(f"{s:.7f}" for s in xyz), int(r[3]), file=out)
    print("RMS distance to reference lift in Å", np.sqrt(np.mean(np.sum((p - x[3])**2, axis=1))))


if __name__ == "__main__":
    frames = list(pictures("close_row"))
    buffer = StringIO()
    for start in (111, 160):
        stroke(frames, start, buffer)
    stroke(frames, 160, buffer, 1.38)
    (ROOT / "crates/apm-md/data/printing_press.xyz").write_text(buffer.getvalue())
