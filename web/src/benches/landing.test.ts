import { expect, test } from "bun:test";
import way from "../../assets/bench/landing.json";
import { barrier, enough, lowest, type Way } from "./crossing";

const landing = { ...way, pair: way.pair as [number, number] };

/** How far apart two atoms are in a picture, Å. */
function apart(picture: number, a: number, b: number): number {
  const place = (atom: number) => landing.places[picture]!.slice(3 * atom, 3 * atom + 3);
  return Math.hypot(...place(a).map((value, axis) => value - place(b)[axis]!));
}

/** How many atoms of a kind are bonded to this one. */
function bonded(picture: number, atom: number, from: number, to: number, reach: number): number {
  return landing.atoms.filter((name, other) => name !== "H" && other >= from && other < to && other !== atom && apart(picture, atom, other) < reach).length;
}

test("the pair gets one bond to the diamond after the other, and keeps all four without the tool", () => {
  const [first, last] = landing.pair;
  const bonds = (picture: number) => [first, last].map((atom) => bonded(picture, atom, 0, first, 1.75));
  expect(landing.places.every((all) => all.length === 3 * landing.atoms.length)).toBe(true);
  expect([0, 4, 7, 12, 14, landing.places.length - 1].map(bonds)).toEqual([[1, 0], [2, 0], [2, 1], [2, 2], [2, 2], [2, 2]]);
  expect([first, last].some((atom) => bonded(landing.places.length - 1, atom, last + 1, landing.atoms.length, 2.6))).toBe(false);
});

test("the hill on the way down is low enough for a mill", () => {
  const down = landing.moved.slice(0, lowest(landing.energy) + 1).map((moved, index): Way[number] => [moved, landing.energy[index]!]);
  const climb = barrier(down);
  expect(climb).toBeCloseTo(0.34, 2);
  expect(enough(climb, 348, { seconds: 10e-6, missed: 3.5e-8 })).toBe(true);
  expect(enough(climb + 0.15, 348, { seconds: 10e-6, missed: 3.5e-8 })).toBe(false);
});
