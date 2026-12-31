import { expect, test } from "bun:test";
import { hardest, pulls, strained } from "./sparking";

test("plates pull harder with the square of the field", () => {
  const gap = { volts: 5, wide: 50e-9, sharp: 30 };
  expect(pulls(gap)).toBeCloseTo(44_271, -1);
  expect(pulls({ ...gap, volts: 10 }) / pulls(gap)).toBeCloseTo(4, 9);
});

test("the smoother the metal, the harder it can pull before it sparks", () => {
  expect(hardest(10) / hardest(100)).toBeCloseTo(100, 9);
  const volts = (1.08e10 / 30) * 50e-9;
  expect(strained({ volts, wide: 50e-9, sharp: 30 })).toBeCloseTo(1, 9);
  expect(pulls({ volts, wide: 50e-9, sharp: 30 })).toBeCloseTo(hardest(30), 3);
});
