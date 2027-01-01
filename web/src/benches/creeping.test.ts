import { expect, test } from "bun:test";
import { activated, bulges, creeps, fills } from "./creeping";

const HELIUM = { name: "Helium", weighs: 4.0026, thick: 0.26e-9 };
const ARGON = { name: "Argon", weighs: 39.95, thick: 0.34e-9 };

test("nothing gets through where there is no room for it", () => {
  expect(creeps(ARGON, { gap: 0.3e-9, wide: 1e-6 })).toBe(0);
  expect(fills(ARGON, { gap: 0.3e-9, wide: 1e-6 })).toBe(Infinity);
  expect(fills(HELIUM, { gap: 0.3e-9, wide: 1e-6 })).toBeLessThan(10);
});

test("a wider seal holds longer, and a wider gap much less", () => {
  const usual = fills(HELIUM, { gap: 0.5e-9, wide: 1e-6 });
  expect(fills(HELIUM, { gap: 0.5e-9, wide: 4e-6 }) / usual).toBeGreaterThan(3);
  expect(fills(HELIUM, { gap: 1e-9, wide: 1e-6 }) / usual).toBeLessThan(0.2);
});

test("a sheet of graphene over such a well bulges by a tenth of a micron at the pressure of air", () => {
  expect(bulges(1e5)).toBeGreaterThan(0.09e-6);
  expect(bulges(1e5)).toBeLessThan(0.14e-6);
  expect(bulges(8e5) / bulges(1e5)).toBeCloseTo(2, 9);
});

test("the entrance barrier vanishes continuously and never speeds up flow", () => {
  const table: [number, number][] = [[1, 1], [2, 0]];
  expect(activated(5, 2, table)).toBe(5);
  expect(activated(5, 1.5, table)!).toBeGreaterThan(5);
  expect(activated(5, 3, table)).toBeUndefined();
});
