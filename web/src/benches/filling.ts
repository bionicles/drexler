// How full pockets get in a gas: the sums behind the test bench.

/** Boltzmann's constant, J/K, and in eV/K. */
const BOLTZMANN = 1.380649e-23;
const IN_EV = 8.617333e-5;
/** What a molecule of acetylene weighs, kg, how large the mouth of a pocket is, m², and how often a molecule in it tries to leave, 1/s. In a tight pocket, it can neither
 * fly nor turn, and has much to gain outside. So it tries far more often than it shakes: from the balance with a gas, 10¹⁴ to 8 · 10¹⁵ times. */
const WEIGHS = 26.04 * 1.66054e-27;
const MOUTH = 1.6e-19;
const TRIES = 2e15;

/** Gas around pockets: its pressure, Pa, how warm it is, K, and how firmly a pocket holds a molecule, eV. */
export interface Gas {
  pressure: number;
  kelvin: number;
  grip: number;
}

/** How often a molecule flies into the mouth of one pocket, 1/s, if none bounces off. */
export function arrives({ pressure, kelvin }: Gas): number {
  return (MOUTH * pressure) / Math.sqrt(2 * Math.PI * WEIGHS * BOLTZMANN * kelvin);
}

/** How often one that is held gets out again, 1/s. */
export function leaves({ kelvin, grip }: Gas): number {
  return TRIES * Math.exp(-grip / (IN_EV * kelvin));
}

/** The share of pockets that are empty after so many seconds in the gas, if all were empty before. */
export function empty(gas: Gas, seconds = Infinity): number {
  const [come, go] = [arrives(gas), leaves(gas)];
  const rests = go / (come + go);
  return rests + (1 - rests) * Math.exp(-(come + go) * seconds);
}
