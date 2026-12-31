import { expect, test } from "bun:test";
import { all, apart, below, chance, highest, landscape, leave, lowest, rate, type State, type Valley } from "./valleys";

const MILL = 348.15;
const MISSED = 3.5e-8;
const SECOND: Valley = { right: 0.35, falls: 1.09, stays: 1e-5 };

test("nobody gets lost: all shares together are one", () => {
  for (const wrong of [undefined, 0.3, 0.6, 1]) {
    for (const right of [0.05, 0.35, 0.6]) {
      const { right: arrived, late, wrong: lost } = leave({ right, wrong, falls: 0.4, stays: 1e-5 }, MILL);
      expect(arrived + late + lost).toBeCloseTo(1, 6);
      expect(Math.min(arrived, late, lost)).toBeGreaterThanOrEqual(0);
    }
  }
});

test("it agrees with going step by step", () => {
  const valley: Valley = { right: 0.4, wrong: 0.45, falls: 0.06, stays: 2e-6 };
  const [goes, back, strays] = [rate(0.4, MILL), rate(0.46, MILL), rate(0.45, MILL)];
  let [a, b, c] = [1, 0, 0];
  const step = 2e-6 / 200_000;
  for (let n = 0; n < 200_000; n++) [a, b, c] = [a + step * (back * b - (goes + strays) * a), b + step * (goes * a - back * b), c + step * strays * a];
  const { right, late, wrong } = leave(valley, MILL);
  expect(late).toBeCloseTo(a, 4);
  expect(right).toBeCloseTo(b, 4);
  expect(wrong).toBeCloseTo(c, 4);
});

test("the limits are those of the list of gaps: 0.46 to climb, and 0.52 apart", () => {
  expect(highest(1e-5, MILL, MISSED)).toBeCloseTo(0.458, 2);
  expect(apart(MILL, MISSED)).toBeCloseTo(0.515, 2);
  const { late } = leave({ right: highest(1e-5, MILL, MISSED), falls: 3, stays: 1e-5 }, MILL);
  expect(late / MISSED).toBeCloseTo(1, 2);
});

test("the less we know, the less sure is even a good step", () => {
  expect(chance(SECOND, MILL, MISSED, 0)).toBe(1);
  expect(chance(SECOND, MILL, MISSED, 0.1)).toBeCloseTo(below((0.458 - 0.35) / 0.1), 2);
  expect(chance(SECOND, MILL, MISSED, 0.2)).toBeLessThan(chance(SECOND, MILL, MISSED, 0.1));
  expect(chance({ ...SECOND, wrong: 0.87 }, MILL, MISSED, 0.1)).toBeLessThan(0.6);
  expect(all([SECOND, SECOND], MILL, 1, MISSED, 0.1)).toBeCloseTo(chance(SECOND, MILL, MISSED, 0.1) ** 2, 12);
});

test("the best temperature lies between too slow and too careless", () => {
  const steps: Valley[] = [SECOND, { right: 0.15, falls: 0.72, wrong: 2.4, stays: 1e-5 }];
  const kelvins = Array.from({ length: 41 }, (_, n) => 200 + 15 * n);
  const { best, chances } = landscape(steps, kelvins, [1], MISSED, 0.1);
  expect(best.kelvin).toBeGreaterThan(300);
  expect(best.kelvin).toBeLessThan(480);
  expect(chances[0]![0]!).toBeLessThan(0.3 * best.chance);
  expect(chances[0]!.at(-1)!).toBeLessThan(best.chance);
});

test("a second visit helps most where little is gained", () => {
  const top: Valley = { right: 0.02, falls: 0.56, stays: 1e-5 };
  expect(chance(top, MILL, MISSED, 0.1)).toBeLessThan(0.7);
  expect(chance({ ...top, visits: 2 }, MILL, MISSED, 0.1)).toBeGreaterThan(0.99);
  // It does not make wrong ways any rarer.
  const risky: Valley = { right: 0.1, wrong: 0.5, falls: 2, stays: 1e-5 };
  expect(chance({ ...risky, visits: 2 }, MILL, MISSED, 0.1)).toBeCloseTo(chance(risky, MILL, MISSED, 0.1), 2);
});

test("what has to wait must be held firmly, and more so in the heat", () => {
  // As many leave as may.
  expect((rate(lowest(1e-3, MILL, MISSED), MILL) * 1e-3) / MISSED).toBeCloseTo(1, 9);
  const loaded: State = { keeps: 1.25, waits: 2e-3 };
  expect(chance(loaded, MILL, MISSED, 0)).toBe(1);
  expect(chance(loaded, 460, MISSED, 0)).toBe(0);
  // So the best temperature comes down.
  const steps: Valley[] = [{ right: 0.44, falls: 5, stays: 1e-5 }];
  const kelvins = Array.from({ length: 41 }, (_, n) => 200 + 10 * n);
  const free = landscape(steps, kelvins, [1, 10], MISSED, 0.1).best;
  const held = landscape([...steps, loaded], kelvins, [1, 10], MISSED, 0.1).best;
  expect(held.kelvin).toBeLessThan(free.kelvin);
  expect(held.chance).toBeLessThan(free.chance);
});
