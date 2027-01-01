import { expect, test } from "bun:test";
import { Gas, wall } from "./gas";

/** Always the same luck, so that a test does not fail by chance. */
function dice(seed: number): () => number {
  return () => {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 2 ** 32;
  };
}

test("the gas is as warm as it should be, and nothing gets lost", () => {
  const gas = new Gas(6, 4, 24, 0, dice(7));
  gas.run(4000, { kelvin: 300, holds: 0.2 });
  let sum = 0;
  for (let n = 0; n < 200; n++) {
    gas.run(40, { kelvin: 300, holds: 0.2 });
    sum += gas.kelvin / 200;
  }
  expect(Math.abs(sum / 300 - 1)).toBeLessThan(0.1);
  expect([...gas.places].every((place, i) => place > -0.4 && place < (i % 2 ? 4.4 : 6.01))).toBe(true);
});

test("a deep pocket stays full, and a shallow one does not", () => {
  const share = (holds: number, kelvin = 300) => {
    const gas = new Gas(6, 4, 24, 0, dice(3));
    gas.run(40_000, { kelvin, holds });
    return gas.held[0]! / gas.time;
  };
  const [deep, shallow] = [share(0.4), share(0.05)];
  expect(deep).toBeGreaterThan(0.6);
  expect(shallow).toBeLessThan(0.5 * deep);
});

test("a closed path around the pocket lip does no work", () => {
  const path = [[0, 0.3], [0, 0.05], [0.6, 0.05], [0.6, 0.3], [0, 0.3]] as const;
  let work = 0;
  for (let i = 1; i < path.length; i++) {
    const [x, y] = path[i - 1]!;
    const [u, v] = path[i]!;
    const dx = (u - x) / 4000, dy = (v - y) / 4000;
    for (let j = 0.5; j < 4000; j++) {
      const [a, b] = wall(x + j * dx, y + j * dy, 0.19);
      work += dx * a + dy * b;
    }
  }
  expect(Math.abs(work)).toBeLessThan(0.0001);
});
