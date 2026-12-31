import { expect, test } from "bun:test";
import steps from "../../assets/bench/round.json";
import { DEPTHS, states, together, TOOLS } from "./states";
import type { Step } from "./round";
import { all } from "./valleys";

const round = steps as unknown as Step[];
const WAITS = 187e-6;

test("what another tool changes are steps of the round", () => {
  const names = new Set(round.map(({ name }) => name));
  for (const { changes } of [...TOOLS, ...DEPTHS]) expect(Object.keys(changes).filter((name) => !names.has(name))).toEqual([]);
});

test("choices add up", () => {
  expect(together({ a: 1, b: 2 }, {}, { b: -0.5 })).toEqual({ a: 1, b: 1.5 });
});

test("a tool that goes lower makes a good round far more likely", () => {
  const [now, lower] = DEPTHS.map(({ changes }) =>
    all(states(round, 1e-5, 1, { keeps: TOOLS[0].keeps, waits: WAITS }, changes).map(({ state }) => state), 348, 1, 1e-7, 0.1),
  );
  expect(lower! / now!).toBeGreaterThan(3);
});

test("an atom of silicon is no remedy: it hardly changes how likely a good round is", () => {
  const [germanium, silicon] = TOOLS.map(({ keeps, changes }) =>
    all(states(round, 1e-5, 2, { keeps, waits: WAITS }, changes).map(({ state }) => state), 348, 1, 1e-7, 0.1),
  );
  expect(silicon! / germanium!).toBeGreaterThan(0.7);
  expect(silicon! / germanium!).toBeLessThan(1.4);
});
