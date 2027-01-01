// Tools that are excited do not react, until they have calmed down: the sums behind the test bench for idle tools.

import { BOLTZMANN } from "./valleys";

/** The share of tools that heat keeps excited, if that takes so much energy, eV, and there are three such states alike. */
export function excited(energy: number, kelvin: number): number {
  const weight = 3 * Math.exp(-energy / (BOLTZMANN * kelvin));
  return weight / (1 + weight);
}

/** The share of tools that are excited when they arrive, and still when they leave after `stays` seconds, if they calm down within
 * `calms` seconds on average. */
export function idle(share: number, stays: number, calms: number): number {
  return share * Math.exp(-stays / calms);
}

/** How slowly they may calm down, s, so that no larger share than `missed` stays idle. */
export function slowest(share: number, stays: number, missed: number): number {
  return share <= missed ? Infinity : stays / Math.log(share / missed);
}
