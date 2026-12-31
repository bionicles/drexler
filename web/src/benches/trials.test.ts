import { expect, test } from "bun:test";
import { between95, passes } from "./trials";

test("whoever hits as often as needed passes about half the time", () => {
  expect(passes(0.8, 100, 80)).toBeGreaterThan(0.5);
  expect(passes(0.8, 100, 80)).toBeLessThan(0.6);
  expect(passes(0.9, 100, 80)).toBeGreaterThan(0.99);
  expect(passes(0.5, 100, 80)).toBeLessThan(1e-6);
  expect(passes(0.3, 10, 0)).toBeCloseTo(1, 9);
});

test("a hundred tries leave the chance open by some percent", () => {
  const [least, most] = between95(90, 100);
  expect(least).toBeCloseTo(0.826, 2);
  expect(most).toBeCloseTo(0.945, 2);
  expect(between95(10, 10)[0]).toBeLessThan(0.75);
});
