import { expect, test } from "bun:test";
import steps from "../../assets/bench/round.json";
import type { Step } from "./round";
import { assess, states } from "./states";
import { rate } from "./valleys";

const round = steps as unknown as Step[];
const missed = 1e-8;
const clock = {
  stays: 1e-5, room: 300,
  drum: { waits: 1.5e-4, daily: 1000, nominal: 900, force: 1, dose: 0.025, binding: 1.4, pitch: 8e-4 },
  exhaust: { missed, visits: 3, takes: 1, tries: 1 },
};
const sample = (steps: Step[], caps = 1) => assess(states(steps, clock, clock.drum.binding, caps), 318, missed, 0.16);

test("the local score includes the ring but never gives odds for the round", () => {
  const { round: whole, subset, tests } = sample(round);
  expect(whole).toBeNull();
  expect(subset).toBeGreaterThan(0);
  expect(subset).toBeLessThan(sample([{ ...round[0]!, ring: undefined }, ...round.slice(1)]).subset!);
  const unknown = round.filter((s) => s.transferUnchecked || s.closing || s.drives);
  expect(tests.some((t) => unknown.some((s) => s.name === t.name))).toBe(false);
  expect(sample(round.map((s) => s.transferUnchecked ? { ...s, climb: 10 } : s)).subset).toBe(subset);
});

test("each limit spends one allowance over the actual number and length of visits", () => {
  const { tests } = sample(round, 2);
  const visits = tests.flatMap(({ state }) => "stays" in state ? [state.visits] : []);
  expect(visits).toEqual([1, 2]);
  for (const { state, limit, temperature } of tests) {
    const perSecond = rate(limit, temperature);
    const loss = "keeps" in state ? -Math.expm1(-perSecond * state.waits) : Math.exp(-perSecond * state.stays) ** state.visits!;
    expect(loss / missed).toBeCloseTo(1, 9);
  }
});
