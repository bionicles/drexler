// How full pockets get in a gas: the sums behind the test bench.

import { BOLTZMANN, KB } from "./valleys";

// Acetylene, kg. CIAAW (2021) https://ciaaw.org/abridged-atomic-weights.htm
// and CODATA (2018) https://physics.nist.gov/cuu/Constants/
const WEIGHS = 2 * (12.011 + 1.008) * 1.6605390666e-27;
// Same assumed square mouth and escape attempts per second as mill::empty_pocket.
const MOUTH = (0.4e-9) ** 2;
const TRIES = 2e15;

/** Gas around pockets: its pressure, Pa, how warm it is, K, and how firmly a pocket holds a molecule, eV. */
export interface Gas {
  pressure: number;
  kelvin: number;
  grip: number;
}

/** How often a molecule flies into the mouth of one pocket, 1/s, if none bounces off. */
export function arrives({ pressure, kelvin }: Gas): number {
  return (MOUTH * pressure) / Math.sqrt(2 * Math.PI * WEIGHS * KB * kelvin);
}

/** How often one that is held gets out again, 1/s. */
export function leaves({ kelvin, grip }: Gas): number {
  return TRIES * Math.exp(-grip / (BOLTZMANN * kelvin));
}

/** The share of pockets that are empty after so many seconds in the gas, if all were empty before. */
export function empty(gas: Gas, seconds = Infinity): number {
  const [come, go] = [arrives(gas), leaves(gas)];
  const rests = go / (come + go);
  return rests + (1 - rests) * Math.exp(-(come + go) * seconds);
}

/** Outside the duct there is no refill. Assume a perfect seal for the rest of the trip. */
export function transport(gas: Gas, filledFor: number, uncovered: number, limit: number) {
  const initial = empty(gas, filledFor);
  const escape = leaves(gas);
  const lost = -Math.expm1(-escape * uncovered);
  const allowed = (Math.log1p(-initial) - Math.log1p(-limit)) / escape;
  return { initial, atTool: initial + (1 - initial) * lost, allowed };
}
