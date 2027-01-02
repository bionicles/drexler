import { expect, test } from "bun:test";
import zoo from "../../assets/bench/zoo.json";
import { picture } from "./playing";

test("a clip runs once, rests at its end and starts again", () => {
  expect(picture(0, 60)).toBe(0);
  expect(picture(1, 60)).toBe(9);
  expect(picture(7.5, 60)).toBe(59);
  expect(picture(59 / 9 + 1.5, 60)).toBeCloseTo(0);
});

test("every clip knows where each of its atoms is in every picture, and follows one new pair", () => {
  expect(zoo.length).toBeGreaterThan(0);
  for (const { atoms, kinds, places } of zoo) {
    expect(kinds.length).toBe(atoms.length);
    expect([...kinds].filter((kind) => kind === "*").length).toBe(2);
    for (const place of places) expect(place.length).toBe(3 * atoms.length);
  }
});
