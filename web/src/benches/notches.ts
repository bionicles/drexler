// The end of a block of diamond, seen along its rows: which rows of atoms each layer has if the end leans out for some layers, and
// then back, and which hydrogens would be in each other's way there. Places count in half rows (see ridges.ts), and upwards in layers.

import { CUBE } from "./ridges";

/** How far a hydrogen is from the middle of its carbon atom, in half rows to the side, and in layers up or down. */
export const REACH = [0.353, 0.706] as const;

/** How far the last row of a layer reaches out if the end leans out for so many layers, and then back for as many. One: it is upright. */
export function reaches(layer: number, leans: number): number {
  const since = ((layer % (2 * leans)) + 2 * leans) % (2 * leans);
  return since <= leans ? since : 2 * leans - since;
}

export interface Hydrogen {
  /** The layer and the row of its atom, and whether it points up (1) or down (-1). */
  layer: number;
  row: number;
  points: number;
  /** Whether that of another atom, two layers on, wants the same place. */
  meets: boolean;
}

/** The hydrogens at the end of a block from one layer up to another, if its rows end with those that `reaches` says. */
export function hydrogens(leans: number, from: number, to: number): Hydrogen[] {
  const has = (layer: number, row: number) => row <= reaches(layer, leans);
  const found: Hydrogen[] = [];
  for (let layer = from; layer < to; layer++) {
    // Of every row, the outer atom has its other two neighbours one row further out: one above, and one below.
    for (let row = reaches(layer, leans); row >= reaches(layer, leans) - 2; row -= 2) {
      for (const points of [1, -1]) {
        if (!has(layer + points, row + 1)) found.push({ layer, row, points, meets: has(layer + 2 * points, row) });
      }
    }
  }
  return found;
}

/** What share of them has no room. */
export function crowded(leans: number): number {
  const all = hydrogens(leans, 0, 2 * leans);
  return all.filter(({ meets }) => meets).length / all.length;
}

/** How deep the notches are, m. */
export function depth(leans: number): number {
  return (leans * CUBE) / 2;
}
