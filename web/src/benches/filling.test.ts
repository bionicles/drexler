import { expect, test } from "bun:test";
import { arrives, empty, leaves, transport } from "./filling";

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

test("a crystal-strength pocket fails on one encounter in a hot mill", () => {
  const mill = { pressure: 1e5, kelvin: 348.15, grip: 0.625 };
  expect((1 - empty(mill)) ** 10000).toBeLessThan(1e-12);
  expect(empty({ ...mill, pressure: 60000, grip: 1 }, 1e-7)).toBeLessThan(1e-7);
  // Open, it loses its molecule within a millionth of a second. The next pocket comes after a hundred times as long.
  expect(1 / leaves(mill)).toBeLessThan(1e-6);
});

test("a full pocket can fail on the way to the tool", () => {
  const gas = { pressure: 60000, kelvin: 348.15, grip: 1.05 };
  const limit = -Math.expm1(Math.log(0.5) / (14 * 9 * 36 * 116)) / 6;
  const travel = (time: number) => transport(gas, 1e-7, time, limit);
  const { initial, allowed, atTool } = travel(0);
  expect(initial).toBeLessThan(limit);
  expect(atTool).toBe(initial);
  expect(travel(allowed).atTool / limit).toBeCloseTo(1, 10);
  expect(travel(1e-7).atTool).toBeLessThan(limit);
  expect(travel(2e-7).atTool).toBeGreaterThan(limit);
  expect(1 - travel(1 / leaves(gas)).atTool).toBeCloseTo((1 - initial) / Math.E, 12);
  expect(transport(gas, 0, 0, limit).allowed).toBeLessThan(0);
});
