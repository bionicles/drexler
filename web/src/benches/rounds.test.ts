import { expect, test } from "bun:test";
import { tells, tugs, well } from "./rounds";

test("a hundred thousand rounds tell of one mistake in almost a million parts", () => {
  expect(tells(1e5)).toBeCloseTo(9e5, 0);
  expect(well(9e5)).toBeGreaterThan(0.9999);
  expect(well(27)).toBeCloseTo(0.361, 2);
});

test("parts of silicon pull at their hands with some thousand pascals", () => {
  const usual = tugs(55, 0.04, 5e-3, 2330);
  expect(usual / 2.0e3).toBeGreaterThan(0.95);
  expect(usual / 2.1e3).toBeLessThan(1.05);
  expect(tugs(110, 0.04, 5e-3, 2330) / usual).toBeCloseTo(4, 9);
});
