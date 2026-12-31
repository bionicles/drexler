import { expect, test } from "bun:test";
import hops from "../../assets/bench/leaving.json";
import { barrier, empties, type Way } from "./crossing";

const CELSIUS = 273.15;

test("both hydrogens come closer from picture to picture, and end lower than they began", () => {
  expect(hops.length).toBe(2);
  for (const { apart, energy, places, atoms, goes } of hops) {
    expect(apart.length).toBe(energy.length);
    expect(places.length).toBe(energy.length);
    expect(places.every((all) => all.length === 3 * atoms.length)).toBe(true);
    expect(atoms[goes]).toBe("H");
    expect(apart.every((now, index) => !index || now < apart[index - 1]!)).toBe(true);
    expect(barrier(apart.map((value, index): Way[number] => [value, energy[index]!]))).toBeLessThan(0.2);
    expect(energy.at(-1)!).toBeLessThan(-0.5);
  }
});

test("a pair leaves germanium as fast as it was measured", () => {
  const leaving = { takes: 1.65, tries: 2.7e13, missed: 3.5e-8 };
  const wait = empties(leaving, 650 + CELSIUS);
  expect(wait).toBeGreaterThan(5e-4);
  expect(wait).toBeLessThan(8e-4);
  // At 550 K, where it was watched, it takes about 50 seconds on average.
  expect(empties({ ...leaving, missed: 1 / Math.E }, 550)).toBeCloseTo(48, -1);
});
