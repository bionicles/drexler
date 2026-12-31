import { expect, test } from "bun:test";
import { conducts, inside, steps } from "./stacking";

test("it gets colder from layer to layer, down to the cooled side", () => {
  const all = steps({ layers: 6, thick: 1e-7, contact: 1e7 });
  expect(all[0]![0]).toBe(1);
  expect(all.at(-1)![1]).toBeCloseTo(0, 12);
  expect(all.flat().every((warm, index, list) => !index || warm < list[index - 1]!)).toBe(true);
});

test("thin layers conduct as well as their contacts let them", () => {
  // Ten million watts for each square metre and degree, and a contact every 100 nanometres: one watt per metre and degree.
  expect(conducts({ layers: 1000, thick: 1e-7, contact: 1e7 })).toBeCloseTo(1, 1);
  expect(conducts({ layers: 1, thick: 1e-3, contact: 1 })).toBeCloseTo(148, 0);
  // Membranes of 100 nanometres have been measured at 40 to 60.
  expect(inside(1e-7)).toBeGreaterThan(30);
  expect(inside(1e-7)).toBeLessThan(60);
});
