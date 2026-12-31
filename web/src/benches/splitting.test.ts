import { expect, test } from "bun:test";
import { crack, gap, holds, shine, strains } from "./splitting";

const SILICON = { modulus: 1.69e11, plate: 0.5e-3, blade: 0.1e-3 };

test("the crack in silicon wafers is a few centimetres long, as in the laboratory", () => {
  // 0.1 J/m² is usual for wafers that were only laid on each other.
  const long = crack(SILICON, 0.1);
  expect(long).toBeGreaterThan(0.02);
  expect(long).toBeLessThan(0.05);
  expect(holds(SILICON, long)).toBeCloseTo(0.1, 6);
});

test("an error in the length counts four times", () => {
  const long = crack(SILICON, 0.1);
  expect(holds(SILICON, 1.02 * long) / 0.1).toBeCloseTo(0.92, 2);
});

test("the gap opens gently at the tip, is as wide as the blade there, and has no kink", () => {
  const [blade, long] = [1e-4, 0.03];
  expect(gap(blade, long, 0)).toBe(0);
  expect(gap(blade, long, long)).toBeCloseTo(blade, 12);
  const slope = (at: number) => (gap(blade, long, at + 1e-6) - gap(blade, long, at)) / 1e-6;
  expect(slope(0.99999 * long) / slope(1.00001 * long)).toBeCloseTo(1, 3);
  expect(slope(0) / slope(long)).toBeLessThan(1e-3);
});

test("closed faces are dark, and the first bright ring is a quarter of a wave wide", () => {
  expect(shine(0, 1e-6, 0)).toBe(0);
  expect(shine(0.25e-6, 1e-6, 0)).toBeCloseTo(1, 9);
  expect(shine(0.25e-6, 1e-6, 1e-6)).toBe(0.5);
});

test("plates are bent as hard as their crack is short", () => {
  const split = { modulus: 1.69e11, plate: 0.5e-3, blade: 0.5e-3 };
  // A board held at one end, pushed aside by half of the blade at the other: its curve at the held end times half its thickness.
  const long = crack(split, 4.3);
  expect(strains(split, 4.3)).toBeCloseTo((split.modulus * split.plate * 1.5 * split.blade) / (2 * long ** 2), -3);
  expect(strains(split, 4.3) / 1e6).toBeCloseTo(66, 0);
});
