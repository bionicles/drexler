import { expect, test } from "bun:test";
import { boxes, named } from "./map";

test("the map shows the chamber around the one in view, and what is behind them", () => {
  const all = boxes([2, 0], 14);
  expect(all.map(({ way }) => way.length)).toEqual([1, ...Array(3).fill(2), ...Array(9).fill(3), ...Array(27).fill(4)]);
  expect(all.some(({ way }) => way.join() === "2,0")).toBe(true);
  // Each stands to the left of the one that it feeds, and they fill its height.
  const [top, low, , high] = all as [(typeof all)[0], (typeof all)[0], unknown, (typeof all)[0]];
  expect(low.x + low.size).toBeCloseTo(top.x);
  expect(low.y + low.size).toBeCloseTo(top.y + top.size);
  expect(high.y).toBeCloseTo(top.y);
  expect(Math.min(...all.map(({ x }) => x))).toBeGreaterThanOrEqual(0);
});

test("it begins at the outermost chamber, and ends at the last", () => {
  expect(boxes([], 14)[0]!.way).toEqual([]);
  expect(Math.max(...boxes(Array(13).fill(1), 14).map(({ way }) => way.length))).toBe(13);
  expect(named([])).toBe("Stage 1");
  expect(named([1, 2])).toBe("Stage 3, above");
});
