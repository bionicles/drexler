// How a molecule gets over a barrier: the sums behind the test bench for loading a tool.

/** Boltzmann's and Planck's constants, eV/K and eV·s, and an electronvolt per ångström in nanonewtons. */
const BOLTZMANN = 8.617333e-5;
const PLANCK = 4.135668e-15;
const NANONEWTON = 1 / 1.602177;

/** A way along which something was followed: how far apart, Å, and the energy, eV. It comes closer from step to step. */
export type Way = [apart: number, energy: number][];

/** The same way when it is pressed with so many nanonewtons. */
export function pressed(way: Way, force: number): Way {
  const from = way[0]![0];
  return way.map(([apart, energy]) => [apart, energy - force * NANONEWTON * (from - apart)]);
}

/** At which step the energy is lowest. */
export function lowest(energy: number[]): number {
  return energy.indexOf(Math.min(...energy));
}

/** The highest climb from any place on the way to a later one, eV. */
export function barrier(way: Way): number {
  let [lowest, climb] = [Infinity, 0];
  for (const [, energy] of way) {
    lowest = Math.min(lowest, energy);
    climb = Math.max(climb, energy - lowest);
  }
  return climb;
}

/** How long it takes to get over it on average, s: Eyring's law. Without a barrier, as long as one try takes. */
export function takes(climb: number, kelvin: number): number {
  const heat = BOLTZMANN * kelvin;
  return (PLANCK / heat) * Math.exp(climb / heat);
}

/** Whether all but this share get over it within so many seconds. */
export function enough(climb: number, kelvin: number, { seconds, missed }: { seconds: number; missed: number }): boolean {
  return takes(climb, kelvin) * Math.log(1 / missed) <= seconds;
}

/** How something leaves that sits on a surface: what it takes, eV, how often it tries, 1/s, and how rarely it may still be there. */
export interface Leaving {
  takes: number;
  tries: number;
  missed: number;
}

/** How long it takes until only that share is left, s. */
export function empties({ takes, tries, missed }: Leaving, kelvin: number): number {
  return -Math.log(missed) / (tries * Math.exp(-takes / (BOLTZMANN * kelvin)));
}
