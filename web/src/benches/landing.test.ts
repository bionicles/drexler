import { expect, test } from "bun:test";
import way from "../../assets/bench/landing.json";
import { barrier, enough, type Way } from "./crossing";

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
  const counts = landing.places.map((_, picture) => bonds(picture).reduce((sum, count) => sum + count));
  expect(counts).toEqual(landing.bonds);
  // None is lost again, and the atom that comes first gets both of its bonds first.
  expect(counts.every((count, n) => !n || count >= counts[n - 1]!)).toBe(true);
  expect(bonds(landing.down - 1)).toEqual([2, 2]);
  expect(bonds(landing.bonds.indexOf(2))).toEqual([2, 0]);
  expect([first, last].some((atom) => bonded(landing.places.length - 1, atom, last + 1, landing.atoms.length, 2.6))).toBe(false);
});

test("the hill on the way down is too high for the mill of the film, and would do at 135 degrees", () => {
  const down = landing.energy.slice(0, landing.down).map((energy, index): Way[number] => [index, energy]);
  const climb = barrier(down);
  expect(climb).toBeCloseTo(0.536, 2);
  expect(enough(climb, 348, { seconds: 10e-6, missed: 3.5e-8 })).toBe(false);
  expect(enough(climb, 408, { seconds: 10e-6, missed: 3.5e-8 })).toBe(true);
});
