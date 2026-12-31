import { expect, test } from "bun:test";
import { dose, flaws, years } from "./ageing";

test("a day at a strong source is worth millions of years", () => {
  expect(years(dose(1000, 24))).toBeCloseTo(2.4e7, 0);
  expect(years(dose(1, 24))).toBeCloseTo(24_000, 6);
});

test("a gram holds enough flaws to count them, even if only one ray in a thousand leaves one", () => {
  expect(flaws(1e-3, dose(1000, 24), 1e-3)).toBeCloseTo(1.5e15, -14);
  expect(flaws(0.2, 100, 1e-3)).toBeCloseTo(2 * flaws(0.1, 100, 1e-3), -6);
});
