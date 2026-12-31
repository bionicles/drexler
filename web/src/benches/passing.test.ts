import { expect, test } from "bun:test";
import { crosses, errs, land, margin } from "./passing";

const MILL = { right: 0.35, wrong: 0.87, kelvin: 348 };

test("half an electronvolt between both passes makes mistakes as rare as a block needs", () => {
  expect(margin(348, 3.5e-8)).toBeCloseTo(0.515, 2);
  expect(errs(MILL)).toBeLessThan(3.5e-8);
  expect(errs({ ...MILL, wrong: 0.35 + margin(348, 3.5e-8) }) / 3.5e-8).toBeCloseTo(1, 6);
  expect(errs({ ...MILL, wrong: 0.35 })).toBeCloseTo(0.5, 12);
});

test("heat makes everything faster, and mistakes more frequent", () => {
  const hot = { ...MILL, kelvin: 1000 };
  expect(crosses(hot).right).toBeGreaterThan(crosses(MILL).right);
  expect(errs(hot)).toBeGreaterThan(1e3 * errs(MILL));
});

test("the land has its valley in the middle, and is as high as it should be at both passes", () => {
  expect(land(MILL, 0)).toBe(0);
  expect(land(MILL, -0.8)).toBeCloseTo(0.35, 12);
  expect(land(MILL, 0.8)).toBeCloseTo(0.87, 12);
  expect(land(MILL, 1.6)).toBeCloseTo(-0.35, 12);
});
