import { expect, test } from "bun:test";
import { arrives, empty, leaves } from "./filling";

const ROOM = { pressure: 1e5, kelvin: 300, grip: 0.5 };

test("at the pressure of air, a molecule comes every few nanoseconds", () => {
  expect(1 / arrives(ROOM)).toBeGreaterThan(1e-9);
  expect(1 / arrives(ROOM)).toBeLessThan(4e-9);
});

test("pockets end as full as arriving and leaving allow", () => {
  expect(empty(ROOM, 0)).toBeCloseTo(1, 12);
  expect(empty(ROOM)).toBeCloseTo(leaves(ROOM) / (leaves(ROOM) + arrives(ROOM)), 12);
  expect(empty(ROOM, 5e-9)).toBeGreaterThan(empty(ROOM));
});

test("more pressure, more grip and more cold all help", () => {
  const usual = empty(ROOM);
  for (const better of [{ pressure: 1e6 }, { grip: 0.6 }, { kelvin: 250 }]) expect(empty({ ...ROOM, ...better })).toBeLessThan(usual);
});
