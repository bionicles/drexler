// A block of diamond that begins on ridges: which rows of atoms each layer has, and what they stand on. This is the shape that
// crates/apm-md/examples/keel.rs tears off its rail. Across the rows, places count in half rows, and upwards in layers.

/** Edge of diamond's cube, m. Rows of a layer are that far apart, and each layer is shifted by half of it. */
export const CUBE = 3.567e-10;
/** Thickness of a layer, and from one pair of atoms in a row to the next, m. */
export const LAYER = CUBE / Math.sqrt(8);
export const PERIOD = CUBE / Math.SQRT2;
/** Pull at which one bond breaks when many are torn at once, N: from our molecular dynamics (`keel`). */
export const BREAKS = 5.2e-9;

export interface Ridges {
  /** From one ridge to the next, in half rows: an even number. */
  apart: number;
  count: number;
}

/** The rows of a layer, from left to right. Layer 0 is the top of the rail: one bare row on each ridge. Below, the rail widens. */
export function rows({ apart, count }: Ridges, layer: number): number[] {
  // Above, each ridge begins with a single row that leans to the right.
  const [middle, reach] = layer > 0 ? [1, layer - 1] : [0, -layer];
  const [left, right] = [middle - apart / 2, (count - 1) * apart + middle + apart / 2];
  const all = new Set<number>();
  for (let ridge = 0; ridge < count; ridge++) {
    for (let aside = -reach; aside <= reach; aside += 2) all.add(ridge * apart + middle + aside);
  }
  return [...all].filter((row) => row >= left && row <= right).sort((a, b) => a - b);
}

/** On how many feet the pairs of a row stand: one atom of each leans to the left, and one to the right. */
export function feet(ridges: Ridges, layer: number, row: number): number {
  const below = rows(ridges, layer - 1);
  return Number(below.includes(row - 1)) + Number(below.includes(row + 1));
}

/** Bonds from one layer to the one below, for each period of the rows. */
export function bonds(ridges: Ridges, layer: number): number {
  return rows(ridges, layer).reduce((sum, row) => sum + feet(ridges, layer, row), 0);
}

/** The first layer in which every pair stands on two feet, but for the sides of the block, which are upright. */
export function full(ridges: Ridges): number {
  for (let layer = 1; ; layer++) {
    if (rows(ridges, layer).slice(1, -1).every((row) => feet(ridges, layer, row) === 2) && layer > 1) return layer;
  }
}
