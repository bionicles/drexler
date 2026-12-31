import { expect, test } from "bun:test";
import { field, pull, stays } from "./pulling";

const POST = { volts: 15, gap: 10e-9, pitch: 100e-9, touches: 5e-4 };

test("fifteen volts across ten nanometres hold over ten times as hard as arms need", () => {
  // What arms need is in crates/apm-core/src/strategy/grip.rs.
  expect(pull(POST) / 4.5e4).toBeGreaterThan(10);
  expect(field(POST)).toBeCloseTo(3e8, -3);
  expect(pull({ ...POST, volts: 30 }) / pull(POST)).toBeCloseTo(4, 12);
});

test("the table is met, and between and beyond its entries the pull falls steadily", () => {
  const at = (gap: number) => pull({ ...POST, gap: gap * POST.pitch }) / (8.854e-12 * (POST.volts / POST.pitch) ** 2);
  expect(at(0.05)).toBeCloseTo(6.34, 6);
  expect(at(0.2)).toBeCloseTo(0.902, 6);
  expect(at(1)).toBeCloseTo(0.0038, 6);
  const gaps = Array.from({ length: 60 }, (_, n) => 0.03 + 0.017 * n);
  expect(gaps.every((gap, n) => !n || at(gap) < at(gaps[n - 1]!))).toBe(true);
});

test("without charges, posts that touch hold more than the attraction across the gap", () => {
  expect(stays({ ...POST, touches: 0 })).toBeCloseTo(1.57e4, -3);
  expect(stays(POST)).toBeGreaterThan(1e5);
  expect(stays({ ...POST, gap: 3e-9 })).toBeGreaterThan(5e5);
});
