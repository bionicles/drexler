import type { Facts } from "../engine";
import type { Step } from "./round";
import { chance, EV, highest, lowest, type State } from "./valleys";

// BH76 mean errors. Assume the same bias and scatter here.
// Furness et al. (2020), https://arxiv.org/pdf/2008.03374 table S8, mean and mean square in kcal/mol.
// Ren et al. (2012), https://arxiv.org/pdf/1203.5536 table IV, two equal groups in eV.
// Thermochemical calorie and mole, NIST (2008) SP 811 and BIPM (2019) doi:10.59161/AUEZ1291.
const KCAL = 4184 / (6.02214076e23 * EV);
const MEAN = -7.124776;
export const SPREAD = Math.sqrt(64.399599 - MEAN ** 2) * KCAL;
export const BIAS = { r2scan: -MEAN * KCAL, pbe0: (0.178 + 0.134) / 2 };

export type Clock = Pick<Facts, "stays" | "roller" | "exhaust">;

export function sequences(steps: Step[]): Step[] {
  return steps.flatMap((step) => step.ring ? [step, step.ring] : [step]);
}

/** Only named local tests enter the score. No calculation connects them all. */
export function states(steps: Step[], { stays, roller, exhaust }: Clock, keeps: number, caps: number) {
  const rows: { name: string; state: State }[] = [];
  const local = (name: string, step: Step, seconds: number, visits = 1) => {
    if (step.climb === null || step.transferUnchecked || step.closing || step.drives) return;
    const right = Math.max(step.climb + BIAS.r2scan, step.second === null ? 0 : step.second + BIAS.pbe0);
    const falls = step.energy[0]! - step.energy.at(-1)!;
    rows.push({ name, state: { right, wrong: step.wrong, falls, stays: seconds, visits } });
  };
  for (const step of steps) {
    if (step.ring) {
      local("Free molecule", step, stays);
      // Give the ring the entire trip to the first taker. Test survival separately over the same interval.
      local("Ring only", step.ring, roller.waits);
      rows.push({ name: "Hold", state: { keeps, waits: roller.waits } });
    }
    if (step.crystal) local(step.name, step, stays, exhaust.visits);
    if (step.cap) local("Give H to diamond", step, stays, caps);
  }
  return rows;
}

export function assess(rows: ReturnType<typeof states>, kelvin: number, missed: number, off: number) {
  const tests = rows.map(({ name, state }) => {
    const limit = "keeps" in state ? lowest(state.waits, kelvin, missed)
      : highest(state.stays, kelvin, missed ** (1 / (state.visits ?? 1)));
    return { name, state, limit, share: chance(state, kelvin, missed, off) };
  });
  const subset = tests.length ? tests.reduce((p, test) => p * test.share, 1) : null;
  return { round: null, subset, tests };
}
