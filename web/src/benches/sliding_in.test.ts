import { expect, test } from "bun:test";
import { found, rests, shifted, takes } from "./sliding_in";

const KEY = { half: 50e-6, steep: 54.7, rubs: 0.3 };

test("a part slides into its place unless it misses the groove or rubs too hard", () => {
  expect(rests(KEY, 30e-6)).toBe("place");
  expect(rests(KEY, -60e-6)).toBe("top");
  expect(rests({ ...KEY, rubs: 1.5 }, 30e-6)).toBe("slope");
  expect(takes({ ...KEY, rubs: 1.5 }, 30e-6)).toBe(Infinity);
});

test("a few hundredths of a millimetre take milliseconds", () => {
  expect(takes(KEY, 30e-6)).toBeGreaterThan(1e-3);
  expect(takes(KEY, 30e-6)).toBeLessThan(1e-2);
});

test("an arm that is good to half a groove loses one part in 20", () => {
  expect(found(KEY, 25e-6)).toBeCloseTo(0.954, 3);
  expect(found(KEY, 10e-6)).toBeGreaterThan(0.999999);
  expect(found({ ...KEY, rubs: 1.5 }, 10e-6)).toBe(0);
});

test("a speck shifts a part by about half its size, and more on gentle slopes", () => {
  expect(shifted({ ...KEY, steep: 90 }, 1e-6)).toBeCloseTo(0.5e-6, 12);
  expect(shifted({ ...KEY, steep: 30 }, 1e-6)).toBeCloseTo(1e-6, 12);
});
