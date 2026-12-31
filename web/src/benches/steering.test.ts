import { expect, test } from "bun:test";
import { ahead, misses, moves, planned, shaped, takes } from "./steering";

const SMALL = { corrections: 20, bits: 10, joints: 4, gate: 1e-17 };

test("the plan begins and ends at rest", () => {
  expect([planned(-1), planned(0), planned(0.5), planned(1), planned(2)]).toEqual([0, 0, 0.5, 1, 1]);
  expect(planned(0.01)).toBeLessThan(1e-4);
});

test("a stiff arm follows by itself, and a soft one swings on", () => {
  const fixed = { ...SMALL, corrections: 0 };
  expect(misses(moves(fixed, 12, 0.1))).toBeLessThan(0.003);
  expect(misses(moves(fixed, 1.5, 0.1))).toBeGreaterThan(0.03);
});

test("corrections calm a soft arm, and cost energy", () => {
  const fixed = misses(moves({ ...SMALL, corrections: 0 }, 1.5, 0.1));
  const steered = misses(moves({ ...SMALL, corrections: 40 }, 1.5, 0.1));
  expect(steered).toBeLessThan(0.5 * fixed);
  expect(takes({ ...SMALL, corrections: 40 })).toBeCloseTo(2 * takes(SMALL), 20);
  expect(takes({ ...SMALL, corrections: 0 })).toBeCloseTo(1e-16, 25);
});

test("a motion that fits the arm leaves it at rest, even if its load is not quite right", () => {
  const fixed = { ...SMALL, corrections: 0 };
  for (const swings of [1.6, 2, 3]) {
    const fits = (at: number) => shaped(at, swings);
    expect([fits(0), fits(1)]).toEqual([0, 1]);
    expect(misses(moves(fixed, swings, 0, fits))).toBeLessThan(0.02);
    expect(misses(moves(fixed, swings, 0.1, fits))).toBeLessThan(0.03);
  }
  expect(misses(moves(fixed, 1.6, 0.1, (at) => shaped(at, 1.6)))).toBeLessThan(0.3 * misses(moves(fixed, 1.6, 0.1)));
});

test("an arm whose shoulder goes ahead by its bending does not swing, as far as its load is known", () => {
  const fixed = { ...SMALL, corrections: 0 };
  const missed = (off: number, plan: (share: number) => number) => misses(moves(fixed, 1.5, off, plan, ahead(plan, 1.5)));
  const steps = (share: number) => shaped(share, 1.5);
  expect(ahead(planned, 1.5)(1.2)).toBe(1);
  expect(missed(0, planned)).toBeLessThan(1e-3);
  expect(missed(0.01, planned)).toBeLessThan(0.002);
  // Both remedies together are better than each of them.
  expect(missed(0.1, steps)).toBeLessThan(0.2 * misses(moves(fixed, 1.5, 0.1, steps)));
  expect(missed(0.1, steps)).toBeLessThan(0.2 * missed(0.1, planned));
});
