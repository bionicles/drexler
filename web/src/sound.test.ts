import { expect, test } from "bun:test";
import { loudness } from "./sound";

test("slow machines tick, and fast ones are silent before their ticks would become a tone", () => {
  expect(loudness(0.03)).toBe(1);
  expect(loudness(3)).toBe(1);
  expect(loudness(8)).toBeGreaterThan(0.2);
  expect(loudness(8)).toBeLessThan(0.8);
  for (const hertz of [15, 20, 440, 9_000, 1e7]) expect(loudness(hertz)).toBe(0);
});
