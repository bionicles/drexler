import { expect, test } from "bun:test";
import asset from "../../assets/bench/round.json";

import { sequences } from "./states";
import type { Step } from "./round";

const steps = sequences(asset as unknown as Step[]);

test("every step has its atoms and energies in every picture", () => {
  for (const { atoms, kinds, energy, places, tall } of steps) {
    expect(kinds.length).toBe(atoms.length);
    expect(energy.length).toBe(places.length);
    expect(places.length).toBeGreaterThan(2);
    expect(places.every((all) => all.length === 3 * atoms.length)).toBe(true);
    expect(tall).toBeLessThan(15);
    // What is drawn as germanium or hydrogen is that.
    expect([...kinds].every((kind, index) => kind === "*" || kind === "T" || kind === "C" || atoms[index] === { G: "Ge", H: "H" }[kind])).toBe(true);
  }
});

test("loading stops before ring closure and both transfers remain unresolved", () => {
  const [loading, ring] = steps;
  expect(loading!.ring).toBe(ring!);
  expect(ring!.energy[0]).toBe(0);
  expect(ring!.climb).toBeGreaterThan(0);
  const spacing = (frame: number[]) => Math.hypot(...frame.slice(0, 3).map((v, i) => v - frame[i + 3]!));
  expect(spacing(loading!.places.at(-1)!)).toBeGreaterThan(spacing(ring!.places[0]!));
  expect(steps.slice(2, 4).every((s) => s.transferUnchecked && s.climb === null)).toBe(true);
});
