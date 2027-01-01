import { expect, test } from "bun:test";
import { along, clock, every, fullPace, story, verdict } from "./verdict";

test("bars show powers of ten, and never leave their track", () => {
  expect(along(0)).toBe(0);
  expect(along(1)).toBeCloseTo(0.2);
  expect(along(100)).toBeCloseTo(0.6);
  expect(along(1e9)).toBe(1);
});

test("equal factors take equal space anywhere inside the capacity scale", () => {
  for (const cars of [0.1, 0.5, 1, 23, 100]) {
    expect(along(cars * 10) - along(cars)).toBeCloseTo(along(cars * 100) - along(cars * 10), 10);
  }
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

test("a day with a fault is told by the clock", () => {
  const day = { shelves: [], cars: [], found: 8.25, waited: 10.5, missing: 3.2 };
  expect(clock(8.25)).toBe("8:15");
  expect(story(day)).toBe("The twin knows by 8:15 what is wrong. Stored blocks last until 10:30. By midnight, 3.2 cars are missing.");
  expect(story({ ...day, waited: null, missing: 0 })).toContain("No car is late");
  expect(story({ ...day, waited: 8, missing: 0.4 })).toContain("at once");
  expect(story({ ...day, found: null })).toContain("does not notice");
});

test("a stack that does not fit is said to be too big", () => {
  const stack = { sheets: 4148, depth: 0.489, left: 0.6, heat: 4.3e8, water: [3.7, 73] as [number, number], scrap: 0.02 };
  expect(fullPace([null, stack])).toContain("no room");
  expect(fullPace([null, stack])).toContain("49 cm deep");
  // A car that is light already is not described twice.
  expect(fullPace([stack, stack])).not.toContain("420");
});
