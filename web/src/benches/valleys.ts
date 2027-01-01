// BIPM (2019), SI definitions, https://doi.org/10.59161/AUEZ1291
export const EV = 1.602176634e-19;
export const KB = 1.380649e-23;
export const BOLTZMANN = KB / EV;
export const ZERO_C = 273.15;
const PLANCK = 6.62607015e-34 / EV;

/** One step that has to happen by itself. All energies are in eV, and count from the beginning of the step. */
export interface Valley {
  /** The right pass, and the lowest wrong one that anybody has found. */
  right: number;
  wrong?: number;
  /** How much lower the goal is. */
  falls: number;
  /** How long a tool stays, s. */
  stays: number;
  /** How often it comes. Whoever has missed once gets another chance, and nobody else is harmed. Once, if left out. */
  visits?: number;
}

/** A state in which nothing should happen, for so many seconds, until the next step. */
export interface Wait {
  /** The lowest pass out of it, eV. */
  keeps: number;
  waits: number;
}

export type State = Valley | Wait;

export interface Shares {
  right: number;
  /** Those that have not gone yet, or have come back. */
  late: number;
  wrong: number;
}

/** How often something gets over such a pass, 1/s: Eyring (1935), doi:10.1063/1.1749604. */
export function rate(pass: number, kelvin: number): number {
  const warm = BOLTZMANN * kelvin;
  return (warm / PLANCK) * Math.exp(-Math.max(0, pass) / warm);
}

/** Where the tools are when they leave. */
export function leave({ right, wrong, falls, stays }: Valley, kelvin: number): Shares {
  const goes = rate(right, kelvin);
  const back = rate(Math.max(0, right) + falls, kelvin);
  const strays = wrong === undefined ? 0 : rate(wrong, kelvin);
  // Two states that empty into each other, and one of them into a third: with a fast and a slow rate.
  const sum = goes + back + strays;
  const fast = 0.5 * (sum + Math.sqrt(Math.max(0, sum ** 2 - 4 * strays * back)));
  const slow = (strays * back) / fast;
  const apart = fast - slow;
  const [a, b] = [Math.exp(-fast * stays), Math.exp(-slow * stays)];
  const late = ((fast - back) * a + (back - slow) * b) / apart;
  // How long they were at the beginning altogether, during which some went the wrong way.
  const there = (((fast - back) / fast) * -Math.expm1(-fast * stays) + (slow ? ((back - slow) / slow) * -Math.expm1(-slow * stays) : back * stays)) / apart;
  const lost = strays * there;
  return { right: (goes * (b - a)) / apart, late, wrong: lost };
}

/** The highest right pass over which all but one in `1 / missed` get in time, eV. */
export function highest(stays: number, kelvin: number, missed: number): number {
  const warm = BOLTZMANN * kelvin;
  return warm * Math.log(((warm / PLANCK) * stays) / Math.log(1 / missed));
}

/** The lowest pass that a state may have, eV, if so few may leave it within so many seconds. */
export function lowest(waits: number, kelvin: number, missed: number): number {
  const warm = BOLTZMANN * kelvin;
  return warm * Math.log(((warm / PLANCK) * waits) / -Math.log1p(-missed));
}

/** Only the tools still at the start can try again. A wrong turn is final. */
export function failure(step: Valley, kelvin: number): number {
  const { late, wrong } = leave(step, kelvin);
  let lost = 1;
  for (let i = 0; i < (step.visits ?? 1); i++) lost = wrong + late * lost;
  return lost;
}

/** Integrate a standard normal by slices. Tails beyond six standard deviations weigh less than 2 parts per billion. */
function average(from: number, value: (z: number) => number): number {
  const start = Math.max(-6, from);
  if (start >= 6) return 0;
  const width = (6 - start) / 48;
  let sum = 0;
  for (let i = 0; i < 48; i++) {
    const z = start + (i + 0.5) * width;
    sum += value(z) * Math.exp(-0.5 * z * z);
  }
  return sum * width / Math.sqrt(2 * Math.PI);
}

/** Fraction of assumed energies that pass the joint test. Draw energies once for all visits. */
export function chance(state: State, kelvin: number, missed: number, off: number): number {
  if ("keeps" in state) {
    const spare = state.keeps - lowest(state.waits, kelvin, missed);
    return off ? below(spare / off) : Number(spare >= 0);
  }
  if (!off) return Number(failure(state, kelvin) <= missed);

  // Even with no wrong way, equilibrium and one-way travel bound the search.
  const late = missed ** (1 / (state.visits ?? 1));
  const least = BOLTZMANN * kelvin * Math.log((1 - late) / late);
  const ceiling = highest(state.stays, kelvin, late);
  const pass = (falls: number, wrong?: number) => {
    const fits = (right: number) => failure({ ...state, right, falls, wrong }, kelvin) <= missed;
    if (ceiling < 0 || !fits(0)) return 0;
    let [low, high] = [0, ceiling];
    for (let i = 0; i < 26; i++) {
      const mid = (low + high) / 2;
      if (fits(mid)) low = mid;
      else high = mid;
    }
    return below((low - state.right) / off);
  };
  const { wrong } = state;
  return average((least - state.falls) / off, (z) => {
    const falls = state.falls + off * z;
    return wrong === undefined ? pass(falls) : average(-6, (w) => pass(falls, wrong + off * w));
  });
}

/** The bell curve's share below a place. */
export function below(at: number): number {
  // Abramowitz and Stegun (1964), https://personal.math.ubc.ca/~cbm/aands/page_299.htm, 7.1.26, right to 1.5 · 10⁻⁷.
  const x = Math.abs(at) / Math.SQRT2;
  const t = 1 / (1 + 0.3275911 * x);
  const tail = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429)))) * Math.exp(-(x ** 2));
  return at < 0 ? 0.5 * tail : 1 - 0.5 * tail;
}
