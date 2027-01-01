import { expect, test } from "bun:test";
import { hardest, pushes, strained } from "./sparking";

test("teeth push harder with the square of the field", () => {
  const gap = { volts: 5, wide: 50e-9, sharp: 30 };
  expect(pushes(gap)).toBeCloseTo(0.04 * 44_271, 0);
  expect(pushes({ ...gap, volts: 10 }) / pushes(gap)).toBeCloseTo(4, 9);
});

test("the smoother the metal, the harder it can push before it sparks", () => {
  expect(hardest(10) / hardest(100)).toBeCloseTo(100, 9);
  const volts = (1.08e10 / 30) * 50e-9;
  expect(strained({ volts, wide: 50e-9, sharp: 30 })).toBeCloseTo(1, 9);
  expect(pushes({ volts, wide: 50e-9, sharp: 30 })).toBeCloseTo(hardest(30), 3);
});
