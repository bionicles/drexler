import { expect, test } from "bun:test";
import { inspect } from "./filling";

test("checking cannot create a load", () => {
  const noGas = inspect(0, 1, 0, 0, 0, 9);
  expect(noGas.pass).toBe(0);
  expect(noGas.bad).toBeNull();
  const checked = inspect(1, 1, 0, 0, 0, 2);
  expect(checked.pass).toBeCloseTo((1 - 1 / Math.E) ** 2, 12);
  expect(checked.bad).toBe(0);
});

test("two independent half doses leave the same empty fraction", () => {
  const once = inspect(5, 0.1, 0, 0.1, 1, 4);
  const twice = inspect(10, 0.1, 0, 0.1, 1, 4);
  expect(once.empty ** 2).toBeCloseTo(twice.empty, 12);
  expect(twice.good + twice.damaged + twice.empty).toBeCloseTo(1, 12);
  expect(twice.bad).toBeCloseTo(1 - twice.good, 12);
});

test("a perfect check trades throughput for yield", () => {
  const one = inspect(25, 0.2, 0.01, 0.03, 0, 1);
  const nine = inspect(25, 0.2, 0.01, 0.03, 0, 9);
  expect(nine.pass).toBeCloseTo(one.good ** 9, 12);
  expect(nine.bad).toBe(0);
});
