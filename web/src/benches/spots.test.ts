import { expect, test } from "bun:test";
import { clean, landed, remaining, tries } from "./spots";

test("dust falls as Poisson's law says", () => {
  const joints = Array.from({ length: 20_000 }, (_, n) => landed(1.5, `joint ${n}`));
  const share = joints.filter((specks) => !specks.length).length / joints.length;
  expect(share).toBeCloseTo(clean(1.5), 1);
  expect(joints.reduce((sum, specks) => sum + specks.length, 0) / joints.length).toBeCloseTo(1.5, 1);
  expect(clean(1.5) * tries(1.5)).toBeCloseTo(1, 12);
});

test("a second closure can only improve the clean share", () => {
  const names = Array.from({ length: 5000 }, (_, n) => String(n));
  const clear = (n: number) => names.filter((name) => !remaining(1, name, n).length);
  const first = clear(0);
  const second = new Set(clear(1));
  expect(first.every((name) => second.has(name))).toBe(true);
  expect(second.size / names.length).toBeCloseTo(1 - (1 - clean(1)) ** 2, 1);
});

test("the same joint always looks the same, and specks lie on it", () => {
  expect(landed(3, "a")).toEqual(landed(3, "a"));
  expect(landed(3, "a")).not.toEqual(landed(3, "b"));
  expect(landed(30, "c").flat().every((place) => place >= 0 && place < 1)).toBe(true);
});
