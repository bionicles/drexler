"""A learned force field in place of the quick quantum method: OrbMol (orb-v3, conservative), trained on 100 million calculations with
wB97M-V/def2-TZVPD (OMol25). It is told how many bonds are open.

While a hydrogen is pulled off our tools, it mostly follows the accurate methods (r2SCAN, PBE0 with def2-SVP) within about 0.1 eV,
where GFN2-xTB is wrong by 0.3 to 2 eV. It is further off when two used takers let go of their hydrogens (up to 0.5 eV), and after a
hydrogen has landed on bare diamond (1.1 eV). `check_learned.py` shows all of this.

One service holds the network, and calculates the pictures of all trials that run at the same time together. So the graphics card is
shared in one place, however many trials there are:

    python learned.py serve            SHARE=0.16 is the part of the card's time that it may take on average, GIGABYTES=3.9 of its
                                       memory, SOCKET=... where the trials find it

    from learned import Learned        in a trial, which needs neither the network nor the card
    energy, slope = Learned(symbols, open_bonds).energy(positions)
"""

import collections
import os
import sys
import time
from multiprocessing.connection import Client, Listener

import numpy as np

SOCKET = os.environ.get("SOCKET", "/tmp/learned.sock")
KEY = b"only against mistakes: the socket itself is readable by its owner alone"


class Learned:
    def __init__(self, symbols, open_bonds=0):
        self.symbols, self.open_bonds, self.line = list(symbols), open_bonds, None

    def energy(self, x, open_bonds=None):
        """Energy, eV, and slope, eV/Å. Waits for the service if that has been started again."""
        energies, slopes = self.energies(np.asarray(x, dtype=float)[None], open_bonds)
        return float(energies[0]), slopes[0]

    def energies(self, x, open_bonds=None):
        """The same for several pictures at once."""
        ask = self.symbols, np.asarray(x, dtype=float), 1 + (self.open_bonds if open_bonds is None else open_bonds)
        for wait in [0] + [5] * 120:
            time.sleep(wait)
            try:
                self.line = self.line or Client(SOCKET, "AF_UNIX", authkey=KEY)
                self.line.send(ask)
                answer = self.line.recv()
                if isinstance(answer, str):
                    raise RuntimeError(answer)
                return answer
            except (ConnectionError, EOFError, FileNotFoundError):
                self.line = None
        raise RuntimeError(f"no service at {SOCKET}")


def serve():
    import queue
    import threading

    import torch
    from ase import Atoms
    from orb_models.forcefield import atomic_system, base, pretrained

    share, gigabytes = float(os.environ.get("SHARE", 0.16)), float(os.environ.get("GIGABYTES", 3.9))
    torch.cuda.set_per_process_memory_fraction(gigabytes * 1e9 / torch.cuda.get_device_properties(0).total_memory)
    network = pretrained.orb_v3_conservative_omol(device="cuda", compile=True, precision="float32-high")
    asked, lines = queue.Queue(), []

    size = lambda asked: len(asked[1][0]) * len(asked[1][1])  # atoms in all its pictures

    def listen(line):
        try:
            while True:
                asked.put((line, line.recv()))
        except (EOFError, ConnectionError):
            lines.remove(line)

    def welcome():
        if os.path.exists(SOCKET):
            os.remove(SOCKET)
        with Listener(SOCKET, "AF_UNIX", backlog=64, authkey=KEY) as door:
            os.chmod(SOCKET, 0o600)
            while True:
                line = door.accept()
                lines.append(line)
                threading.Thread(target=listen, args=(line,), daemon=True).start()

    def answer(batch):
        graphs = [
            atomic_system.ase_atoms_to_atom_graphs(
                Atoms(symbols, x, info=dict(charge=0, spin=spin)), system_config=network.system_config, device="cuda"
            )
            for _, (symbols, pictures, spin) in batch
            for x in pictures
        ]
        out = network.predict(base.batch_graphs(graphs))
        torch.cuda.synchronize()
        energies = out["energy"].detach().double().cpu().numpy().reshape(-1)
        forces, energies = iter(out["grad_forces"].detach().double().cpu().numpy()), iter(energies)
        for line, (symbols, pictures, _) in batch:
            found = [next(energies) for _ in pictures]
            slopes = -np.array([[next(forces) for _ in symbols] for _ in pictures])
            try:
                if line:
                    line.send((np.array(found), slopes))
            except ConnectionError:
                pass

    # The first calls translate the network for the card, which takes the processor long; so they come before the trials.
    chain = [[0.0, 0.0, 1.5 * k] for k in range(40)]
    for some in (1, 2, 3):
        answer([(None, (["C"] * 40, np.array([chain] * some), 1))])
    threading.Thread(target=welcome, daemon=True).start()
    room = int(os.environ.get("ATOMS", 260 * gigabytes))  # atoms at once that fit into the memory
    print(f"ready, {room} atoms at once", flush=True)
    since, pictures, batches, busy, held, quick = time.time(), 0, 0, 0.0, None, {}
    while True:
        batch = [held or asked.get()]
        held, atoms, begin = None, size(batch[0]), time.perf_counter()
        # Those who were answered together ask again at nearly the same time: wait a moment for the others.
        while len(batch) < len(lines) and atoms < room and time.perf_counter() - begin < 0.05:
            try:
                nxt = asked.get(timeout=0.01)
            except queue.Empty:
                continue
            if atoms + size(nxt) > room:
                held = nxt
                break
            batch.append(nxt)
            atoms += size(nxt)
        begin = time.perf_counter()
        try:
            answer(batch)
        except torch.OutOfMemoryError:  # one after the other then
            torch.cuda.empty_cache()
            room = max(atoms // 2, size(batch[0]))
            print(f"too little memory for {atoms} atoms at once, from now on {room}", flush=True)
            for one in batch:
                answer([one])
        worked = time.perf_counter() - begin
        # While others use the card too, much of this time went by waiting for them. What we took ourselves is as long as the quickest
        # of the last calls of this size.
        last = quick.setdefault(round(4 * np.log2(atoms)), collections.deque(maxlen=200))
        quickest = min(last, default=worked)
        last.append(worked)
        worked = min(worked, quickest)
        time.sleep(max(0.0, worked / share - (time.perf_counter() - begin)))
        pictures, batches, busy = pictures + len(batch), batches + 1, busy + worked
        if time.time() - since > 60:
            memory = torch.cuda.max_memory_reserved() / 1e9
            print(f"{time.strftime('%H:%M')} {len(lines)} trials, {pictures / (time.time() - since):.1f} pictures/s, {pictures / batches:.1f} at once, "
                  f"{busy / batches:.3f} s each time, card's time {busy / (time.time() - since):.0%}, memory {memory:.1f} GB", flush=True)
            since, pictures, batches, busy = time.time(), 0, 0, 0.0


if __name__ == "__main__" and sys.argv[1:] == ["serve"]:
    serve()
