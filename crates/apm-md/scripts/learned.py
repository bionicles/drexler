"""A learned force field in place of the quick quantum method: OrbMol (orb-v3, conservative), trained on 100 million calculations with
wB97M-V/def2-TZVPD (OMol25). It is told how many bonds are open.

While a hydrogen is pulled off our tools, it mostly follows the accurate methods (r2SCAN, PBE0 with def2-SVP) within about 0.1 eV,
where GFN2-xTB is wrong by 0.3 to 2 eV. It is further off when two used takers let go of their hydrogens (up to 0.5 eV), and after a
hydrogen has landed on bare diamond (1.1 eV). `check_learned.py` shows all of this. Do not use it for gold, nor for open faces of
diamond: there, its energy jumps by an electronvolt or two with the number of open bonds that it is told, without any order. Even told the
right number, it is off by up to 1.3 eV while a pair lands on a bare row (../data/turned_landing.txt). It can show where atoms go there, and not how high
a hill is.

One service holds the network, and calculates the pictures of all trials that run at the same time together. So the graphics card is
shared in one place, however many trials there are:

    python learned.py serve            SHARE=0.16 is the part of the card's time that it may take on average, GIGABYTES=3.9 of its
                                       memory, SOCKET=... where the trials find it

    from learned import Learned        in a trial, which needs neither the network nor the card
    energy, slope = Learned(symbols, open_bonds).energy(positions)
"""

import collections
import json
import os
import sys
import time
from multiprocessing.connection import Client, Listener

import numpy as np

SOCKET = os.environ.get("SOCKET", "/tmp/learned.sock")
KEY = b"only against mistakes: the socket itself is readable by its owner alone"


class Learned:
    """OPEN_BONDS says how many bonds are open in all. Several numbers may be given: then each picture gets the one with the lowest
    energy. That is for two loose ends that pair up or part. It does not make open faces of diamond reliable."""

    def __init__(self, symbols, open_bonds=0):
        self.symbols, self.lines = list(symbols), {}
        self.open_bonds = [open_bonds] if isinstance(open_bonds, int) else list(open_bonds)
        self.chosen = None

    def energy(self, x):
        """Energy, eV, and slope, eV/Å, of one picture."""
        energies, slopes = self.energies(np.asarray(x, dtype=float)[None])
        return float(energies[0]), slopes[0]

    def energies(self, x):
        """The same for several pictures at once. `chosen` then says how many bonds are open in each."""
        x = np.asarray(x, dtype=float)
        # All questions leave before the first answer comes, so that the service can work on them together.
        for n in self.open_bonds[1:]:
            self.send(x, n)
        found = [self.ask(x, n) for n in self.open_bonds]
        lowest = np.argmin([energies for energies, _ in found], axis=0)
        self.chosen = [self.open_bonds[k] for k in lowest]
        return tuple(np.array([found[k][part][i] for i, k in enumerate(lowest)]) for part in (0, 1))

    def send(self, x, open_bonds):
        """Asks the service, on a line of its own for every number of open bonds. False if there is none now."""
        try:
            line, _ = self.lines.get(open_bonds) or (Client(SOCKET, "AF_UNIX", authkey=KEY), None)
            line.send((self.symbols, x, 1 + open_bonds))
            self.lines[open_bonds] = (line, x)
            return True
        except (ConnectionError, EOFError, FileNotFoundError):
            self.lines.pop(open_bonds, None)
            return False

    def ask(self, x, open_bonds):
        """The answer. Asks first if that has not happened yet, and waits for the service if it has been started again."""
        for wait in [0] + [5] * 120:
            time.sleep(wait)
            line, asked = self.lines.get(open_bonds, (None, None))
            if asked is not x and not self.send(x, open_bonds):
                continue
            line = self.lines[open_bonds][0]
            try:
                answer = line.recv()
                self.lines[open_bonds] = (line, None)
                if isinstance(answer, str):
                    raise RuntimeError(answer)
                return answer
            except (ConnectionError, EOFError):
                self.lines.pop(open_bonds, None)
        raise RuntimeError(f"no service at {SOCKET}")


def fall(x, push, steps, small, together=False, stride=0.05):
    """Moves pictures along the push until it is small: fast inertial relaxation (FIRE), each picture for itself or all in step, as the
    pictures of a band have to: otherwise it tangles. No atom goes further than the stride, Å, at a time."""
    speed, step, mix, good = np.zeros_like(x), np.full(len(x), 0.05), np.full(len(x), 0.1), np.zeros(len(x), int)
    worst = np.full(len(x), np.inf)
    for n in range(steps):
        force, note = push(x, worst.max())
        worst = np.linalg.norm(force, axis=2).max(axis=1)
        if worst.max() < small:
            break
        all_of = (lambda v: np.full(len(x), v.sum())) if together else (lambda v: v)
        along = all_of((force * speed).sum(axis=(1, 2))) > 0
        size = lambda v: np.sqrt(all_of((v**2).sum(axis=(1, 2))))[:, None, None] + 1e-12
        speed = np.where(along[:, None, None], (1 - mix[:, None, None]) * speed + mix[:, None, None] * force / size(force) * size(speed), 0)
        good = np.where(along, good + 1, 0)
        step = np.where(along & (good > 5), np.minimum(step * 1.1, 0.12 if together else 0.25), np.where(along, step, step * 0.5))
        mix = np.where(along & (good > 5), mix * 0.99, np.where(along, mix, 0.1))
        speed = speed + force * step[:, None, None]
        move = speed * step[:, None, None]
        far = np.linalg.norm(move, axis=2).max(axis=1)
        x = x + move * np.minimum(1, stride / ((far.max() if together else far) + 1e-12) * np.ones(len(x)))[:, None, None]
        if n % 20 == 0:
            print(json.dumps(dict(step=n, push=round(float(worst.max()), 3), **note)), flush=True)
    return x, n, float(worst.max())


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

    def calculate(batch):
        """Energies and slopes for each of those who asked."""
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
        return [
            (np.array([next(energies) for _ in pictures]), -np.array([[next(forces) for _ in symbols] for _ in pictures]))
            for _, (symbols, pictures, _) in batch
        ]

    def in_parts(line, asked):
        """The same for one who asked, with fewer pictures at a time if they do not fit into the memory."""
        symbols, pictures, spin = asked
        if len(pictures) == 1 or size((line, asked)) <= room:
            try:
                return calculate([(line, asked)])[0]
            except torch.OutOfMemoryError:
                torch.cuda.empty_cache()
                if len(pictures) == 1:
                    return f"{len(symbols)} atoms do not fit into the memory"
        half = len(pictures) // 2
        parts = [in_parts(line, (symbols, part, spin)) for part in (pictures[:half], pictures[half:])]
        return next((part for part in parts if isinstance(part, str)), None) or tuple(map(np.concatenate, zip(*parts)))

    def answer(batch, results):
        for (line, _), result in zip(batch, results):
            try:
                line.send(result)
            except ConnectionError:
                pass

    # The first calls translate the network for the card, which takes the processor long; so they come before the trials.
    chain = [[0.0, 0.0, 1.5 * k] for k in range(40)]
    for some in (1, 2, 3):
        calculate([(None, (["C"] * 40, np.array([chain] * some), 1))])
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
            answer(batch, calculate(batch) if len(batch) > 1 else [in_parts(*batch[0])])
        except torch.OutOfMemoryError:  # one after the other then
            torch.cuda.empty_cache()
            room = atoms // 2
            print(f"too little memory for {atoms} atoms at once, from now on {room}", flush=True)
            for one in batch:
                answer([one], [in_parts(*one)])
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
