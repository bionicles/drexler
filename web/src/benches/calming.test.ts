import { expect, test } from "bun:test";
import { excited, idle, slowest } from "./calming";

test("a fifth of an electronvolt leaves almost one in a thousand excited at room temperature", () => {
  expect(excited(0.21, 298)).toBeCloseTo(8.4e-4, 4);
  expect(excited(0.21, 80)).toBeLessThan(1e-12);
  expect(excited(0, 298)).toBeCloseTo(0.75, 12);
});

test("ten times the time to calm down makes idle tools as rare as they have to be", () => {
  const share = excited(0.21, 298);
  const calms = slowest(share, 1e-5, 3.5e-8);
  expect(1e-5 / calms).toBeCloseTo(10.1, 1);
  expect(idle(share, 1e-5, calms) / 3.5e-8).toBeCloseTo(1, 9);
  expect(slowest(1e-9, 1e-5, 3.5e-8)).toBe(Infinity);
});
