import { expect, test } from "bun:test";
import asset from "../../assets/bench/round.json";
import { hills, needed, requiredPush, unfinished, type Cut } from "./closing";
import { rate } from "./valleys";

const cuts = asset.find((step) => step.closing)!.closing as unknown as Cut[];
const hot = 348.15;
const cold = 318.15;
const missed = 1e-8;

test("equal irreversible rates require at least two events in a Poisson process", () => {
  const t = 0.5;
  expect(unfinished(3, 3, 0, 0)(t)).toBeCloseTo((1 + 3 * t) * Math.exp(-3 * t), 12);
});

test("the reversible solution follows the flow through both bonds", () => {
  let [open, one, both] = [1, 0, 0];
  const dt = 1e-5;
  for (let i = 0; i < 100000; i++) {
    const left = (2 * open - one) * dt;
    const right = (3 * one - 4 * both) * dt;
    open -= left;
    one += left - right;
    both += right;
  }
  const remaining = unfinished(2, 3, 1, 4);
  expect(remaining(1)).toBeCloseTo(1 - both, 5);
  expect(remaining(Infinity)).toBeCloseTo(1 - 6 / (1 * 4 + 2 * 4 + 2 * 3), 12);
});

test("small cuts can fit, both deeper gaps miss even with an ideal push, and partial paths have no time", () => {
  const gaps = cuts.filter((cut) => cut.label.startsWith("Deeper"));
  expect(gaps.length).toBeGreaterThanOrEqual(2);
  for (const cut of gaps) {
    const free = hills(cut, 0);
    const pushed = hills(cut, 1);
    const time = needed(free, hot, missed)!;
    expect(time).toBeGreaterThan(3600);
    expect(time).toBeGreaterThan(needed(pushed, hot, missed)!);
    expect(needed(pushed, hot, missed)!).toBeGreaterThan(1);
    expect(needed(free, cold, missed)!).toBeGreaterThan(time);
    // Reopening cannot make closure faster than a one-way hop over the larger hill.
    expect(time).toBeGreaterThanOrEqual(-Math.log(missed) / rate(Math.max(free.first, free.second!), hot));
  }
  const times = cuts.map((cut) => needed(hills(cut, 0), cold, missed));
  expect(times.some((t) => t !== null && t < 1e-3)).toBe(true);
  expect(times).toContain(null);
});

test("in a slab without edges, both bonds close long before the next drum, even with a tenth of an electronvolt more", () => {
  const slabs = cuts.filter((cut) => cut.label.startsWith("Slab"));
  expect(slabs.length).toBe(2);
  for (const cut of slabs) {
    const { first, second, back, reopen } = hills(cut, 0);
    expect([first, second]).toEqual([0, 0]);
    const higher = { first: first + 0.1, second: second! + 0.1, back: back! + 0.1, reopen: reopen! + 0.1 };
    expect(needed(higher, cold, missed)!).toBeLessThan(1e-9);
  }
});

test("a push can move the highest point and changes the way back too", () => {
  const cut: Cut = { way: [[3, 0], [3, 1], [1, 1.5], [1, 0], [0, 0]], rests: [0, 3, 4], label: "" };
  const free = hills(cut, 0);
  const load = hills(cut, 1);
  expect(load.first).toBe(cut.way[1]![1]);
  expect(load.back!).toBeGreaterThan(free.back!);
});

test("the weaker push fails at least one cold cut", () => {
  const contact = 1e-5;
  const threshold = requiredPush(cuts, cold, missed, contact);
  const fits = (force: number) => cuts.every((cut) => (needed(hills(cut, force), cold, missed) ?? 0) <= contact);
  expect(fits(threshold)).toBe(true);
  expect(fits(threshold * 0.999)).toBe(false);
});
