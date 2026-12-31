import { expect, test } from "bun:test";
import steps from "../../assets/bench/round.json";

test("every step has its atoms and energies in every picture", () => {
  expect(steps.length).toBe(10);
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

test("what has to go by itself in the mill is fast enough, by both methods, but for the landing", () => {
  const alone = steps.filter((step) => !("drives" in step));
  expect(alone.length).toBe(7);
  for (const { name, climb, second, energy } of alone) {
    // Our tool needs 0.54 there: too much for ten microseconds at 75 degrees.
    expect(Math.max(climb, second ?? 0) < 0.46).toBe(name !== "The pair is laid");
    expect(energy.at(-1)!).toBeLessThan(-0.5);
  }
});
