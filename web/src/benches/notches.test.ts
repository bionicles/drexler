import { expect, test } from "bun:test";
import { crowded, depth, hydrogens, reaches } from "./notches";

test("each layer ends half a row further out or in than the one below", () => {
  for (const leans of [1, 2, 4, 9]) {
    for (let layer = -20; layer < 40; layer++) expect(Math.abs(reaches(layer + 1, leans) - reaches(layer, leans))).toBe(1);
  }
});

test("at an upright end, no hydrogen has room, and at a leaning one, only those at the bottom of the notches have none", () => {
  expect(crowded(1)).toBe(1);
  // One pair in each notch, of one hydrogen for every layer.
  for (const leans of [2, 4, 10]) expect(crowded(leans)).toBeCloseTo(1 / leans, 9);
  for (const { layer, meets } of hydrogens(4, 0, 8)) expect(meets).toBe(layer === 1 || layer === 7);
});

test("four layers make notches as deep as the list of gaps says", () => {
  expect(depth(4)).toBeCloseTo(0.71e-9, 11);
});
