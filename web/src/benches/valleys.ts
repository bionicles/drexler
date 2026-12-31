// One round of a tool as a machine with states. Each step is a valley with several passes: the right one, the way back over it, and wrong
// ones. This says how many tools get where in the time that they have, and how likely it is that all steps are good enough, although we
// do not know the passes exactly.

const BOLTZMANN = 8.617333e-5;
const PLANCK = 4.135667e-15;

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

/** How often something gets over such a pass, 1/s: Eyring's law. */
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

/** By how much something has to be higher so that only `missed` of all take it, or go back, eV. */
export function apart(kelvin: number, missed: number): number {
  return BOLTZMANN * kelvin * Math.log(1 / missed);
}

/** The lowest pass that a state may have, eV, if so few may leave it within so many seconds. */
export function lowest(waits: number, kelvin: number, missed: number): number {
  const warm = BOLTZMANN * kelvin;
  return warm * Math.log(((warm / PLANCK) * waits) / missed);
}

/** How likely it is that a step or a state in between is good enough, if each of its energies is off by about `off` eV, up or down, as by the bell curve. */
export function chance(state: State, kelvin: number, missed: number, off: number): number {
  if ("keeps" in state) {
    const spare = state.keeps - lowest(state.waits, kelvin, missed);
    return off ? below(spare / off) : Number(spare >= 0);
  }
  const { right, wrong, falls, stays, visits = 1 } = state;
  // On each of several visits, more may miss, but not more may go wrong.
  const late = missed ** (1 / visits);
  const [limit, least, margin] = [highest(stays, kelvin, late), apart(kelvin, late), apart(kelvin, missed)];
  if (!off) return Number(right <= limit && falls >= least && (wrong === undefined || wrong - right >= margin));
  const falling = below((falls - least) / off);
  // For every height that the right pass may have, up to the limit: is the wrong one high enough above it?
  const end = Math.min(5, (limit - right) / off);
  if (end <= -5) return 0;
  const steps = 40;
  const wide = (end + 5) / steps;
  let sum = 0;
  for (let n = 0; n < steps; n++) {
    const at = -5 + (n + 0.5) * wide;
    const pass = Math.max(0, right + at * off);
    sum += wide * Math.exp(-0.5 * at ** 2) * (wrong === undefined ? 1 : below((wrong - margin - pass) / off));
  }
  return (sum / Math.sqrt(2 * Math.PI)) * falling;
}

/** The bell curve's share below a place. */
export function below(at: number): number {
  // Abramowitz and Stegun, 7.1.26: right to 1.5 · 10⁻⁷.
  const x = Math.abs(at) / Math.SQRT2;
  const t = 1 / (1 + 0.3275911 * x);
  const tail = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429)))) * Math.exp(-(x ** 2));
  return at < 0 ? 0.5 * tail : 1 - 0.5 * tail;
}

/** The chance that all steps are good enough, if tools stay `longer` times as long as they do. */
export function all(states: State[], kelvin: number, longer: number, missed: number, off: number): number {
  return states.reduce((whole, state) => whole * chance(lengthened(state, longer), kelvin, missed, off), 1);
}

/** The same state if tools stay so many times as long where they have work to do. Drums turn more slowly then, so tools also wait longer. */
export function lengthened(state: State, longer: number): State {
  return "keeps" in state ? { ...state, waits: longer * state.waits } : { ...state, stays: longer * state.stays };
}

export interface Best {
  kelvin: number;
  longer: number;
  chance: number;
}

/** The whole landscape: the chance at every temperature and for every time, row by row, and where it is best. */
export function landscape(states: State[], kelvins: number[], times: number[], missed: number, off: number): { chances: number[][]; best: Best } {
  const chances = times.map((longer) => kelvins.map((kelvin) => all(states, kelvin, longer, missed, off)));
  let best: Best = { kelvin: kelvins[0]!, longer: times[0]!, chance: -1 };
  chances.forEach((row, t) =>
    row.forEach((chance, k) => {
      if (chance > best.chance + 1e-9) best = { kelvin: kelvins[k]!, longer: times[t]!, chance };
    }),
  );
  return { chances, best };
}
