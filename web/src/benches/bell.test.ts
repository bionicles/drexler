import { expect, test } from "bun:test";
import { bell } from "./bell";

test("tries are spread like a bell of width one in both directions", () => {
  const tries = Array.from({ length: 20_000 }, (_, n) => bell(n));
  for (const side of [0, 1] as const) {
    const mean = tries.reduce((sum, at) => sum + at[side], 0) / tries.length;
    const wide = Math.sqrt(tries.reduce((sum, at) => sum + at[side] ** 2, 0) / tries.length);
    expect(Math.abs(mean)).toBeLessThan(0.02);
    expect(Math.abs(wide - 1)).toBeLessThan(0.02);
  }
  // One in e² lies further out than two.
  const far = tries.filter(([x, y]) => Math.hypot(x, y) > 2).length / tries.length;
  expect(Math.abs(far / Math.exp(-2) - 1)).toBeLessThan(0.05);
});
