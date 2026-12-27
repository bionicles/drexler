import { expect, test } from "bun:test";
import film from "../../assets/bench/loading.json";
import { barrier, pressed, takes, type Way } from "./crossing";

const [comes, ...hydrogens] = film as unknown as { apart: number[]; checked: [number, number][] }[];
const way: Way = comes!.checked.map(([step, energy]) => [comes!.apart[step]!, energy]);

test("acetylene has to climb by 0.72 to get on to the tool, and by 0.43 if it is pressed", () => {
  expect(barrier(way)).toBeCloseTo(0.72, 2);
  expect(barrier(pressed(way, 0.5))).toBeCloseTo(0.43, 1);
  expect(barrier(pressed(way, 5))).toBe(0);
});

test("from there on, it only goes down", () => {
  const ends = [way.at(-1)![1], ...hydrogens.map(({ checked }) => checked.at(-1)![1])];
  expect(ends.every((energy, index) => energy < (ends[index - 1] ?? 0))).toBe(true);
});

test("a tenth of an electronvolt makes it take about fifty times as long in a warm room", () => {
  expect(takes(0.6, 300) / takes(0.5, 300)).toBeCloseTo(Math.exp(0.1 / (8.617333e-5 * 300)), 3);
  expect(takes(0.9, 300)).toBeGreaterThan(100);
});
