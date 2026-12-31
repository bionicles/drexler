import { expect, test } from "bun:test";
import { bonds, feet, full, type Ridges, rows } from "./ridges";

const USUAL: Ridges = { apart: 8, count: 4 };

test("every pair stands on something, and the ridges close to a full face", () => {
  for (const apart of [4, 6, 8, 12, 16]) {
    const ridges = { apart, count: 4 };
    for (let layer = 1; layer < 20; layer++) expect(rows(ridges, layer).every((row) => feet(ridges, layer, row) >= 1)).toBe(true);
    expect(full(ridges)).toBeLessThanOrEqual(apart / 2 + 2);
    // From there on, there is no gap in any layer.
    for (let layer = full(ridges); layer < 20; layer++) {
      const here = rows(ridges, layer);
      expect(here.every((row, n) => !n || row - here[n - 1]! === 2)).toBe(true);
    }
  }
});

test("the joint is weakest right above the rail", () => {
  const all = Array.from({ length: 12 }, (_, n) => bonds(USUAL, n + 1));
  expect(all.slice(0, 5)).toEqual([4, 8, 16, 24, 32]);
  expect(Math.min(...all.slice(1))).toBe(2 * all[0]!);
  // Below its bare row, the rail holds with both feet of each pair.
  expect(rows(USUAL, 0).every((row) => rows(USUAL, -1).includes(row - 1) && rows(USUAL, -1).includes(row + 1))).toBe(true);
});
