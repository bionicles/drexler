import { expect, test } from "bun:test";
import { failed, fails, heats } from "./wearing";

test("half of all sliders fail before the usual distance, and the worst of twenty long before", () => {
  expect(failed(1e6, 1e6)).toBeCloseTo(0.5, 12);
  expect(fails(1e6, 0.5)).toBeCloseTo(1e6, 3);
  expect(fails(1e6, 0.05)).toBeLessThan(0.3e6);
  expect(failed(1e6, fails(1e6, 0.3))).toBeCloseTo(0.3, 12);
});

test("fast sliders under load get hot", () => {
  expect(heats(1e5, 10)).toBe(1e6);
});
