import { expect, test } from "bun:test";
import { along, every, verdict } from "./verdict";

test("bars show powers of ten, and never leave their track", () => {
  expect(along(0)).toBe(0);
  expect(along(1)).toBeCloseTo(0.2);
  expect(along(100)).toBeCloseTo(0.6);
  expect(along(1e9)).toBe(1);
});

test("the verdict says how sure the twin is", () => {
  expect(verdict({ fault: null, clearer: 16, misfit: 7 }, false)).toBe("The twin sees nothing unusual.");
  expect(verdict({ fault: null, clearer: 2, misfit: 9 }, true)).toContain("too small");
  expect(verdict({ fault: ["Water", 0.5], clearer: 300, misfit: 8 }, true)).toContain("No other fault");
  expect(verdict({ fault: ["Water", 0.1], clearer: 3, misfit: 8 }, true)).toContain("almost as well");
});

test("a slider for days speaks English", () => {
  expect([1, 7].map(every)).toEqual(["every day", "every 7 days"]);
});
