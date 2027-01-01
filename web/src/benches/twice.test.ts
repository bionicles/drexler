import { expect, test } from "bun:test";
import film from "../../assets/bench/twice.json";
import type { Twice } from "./twice";

const rounds = film as unknown as Twice;
const { atoms, kinds, places, stages } = rounds;
const at = (picture: number, atom: number) => [0, 1, 2].map((axis) => places[picture]![3 * atom + axis]! / 100);
const apart = (picture: number, a: number, b: number) => Math.hypot(...at(picture, a).map((value, axis) => value - at(picture, b)[axis]!));
const last = places.length - 1;
/** The two atoms of carbon that are laid in each round. */
const PAIRS = [[37, 38], [41, 42]];

test("every atom is in every picture", () => {
  expect(atoms.length).toBe(165);
  expect(kinds.length).toBe(atoms.length);
  expect(places.every((place) => place.length === 3 * atoms.length)).toBe(true);
});

test("in the end, each laid atom has three carbon neighbours and no germanium", () => {
  for (const atom of PAIRS.flat()) {
    const near = atoms.flatMap((name, other) => (other !== atom && apart(last, atom, other) < 1.7 ? [name] : []));
    expect(near).toEqual(["C", "C", "C"]);
    expect(Math.min(apart(last, atom, 0), apart(last, atom, 1))).toBeGreaterThan(4);
  }
});

test("each taker has one hydrogen in the end", () => {
  for (const [taker, hydrogen] of [[45, 39], [51, 40], [57, 43], [63, 44]]) expect(apart(last, taker!, hydrogen!)).toBeLessThan(1.2);
});

test("no two atoms are ever in the same place", () => {
  for (let picture = 0; picture <= last; picture += 5) {
    for (let a = 0; a < atoms.length; a++) for (let b = 0; b < a; b++) expect(apart(picture, a, b)).toBeGreaterThan(0.9);
  }
});

test("both rounds go through the same stages", () => {
  const [first, second] = [0, 1].map((turn) => stages.filter((one) => one.turn === turn).map(({ says }) => says));
  // Only in the second one, the last bonds wait for heat.
  expect(first!.slice(1)).toEqual(second!.filter((says) => !says.includes("Heat")));
  expect(stages.every(({ at }, n) => at > (stages[n - 1]?.at ?? -1))).toBe(true);
});
