// How hard a small electric motor pushes, and when it sparks: the sums behind the test bench.

/** The permittivity of empty space, F/m. */
const EMPTY = 8.8541878e-12;
/** At this field, V/m, metal gives way at its sharpest spot, and it sparks: measured for copper in vacuum, whatever the gap
 * (Descoeudres and others, 2009, doi.org/10.1103/PhysRevSTAB.12.092001). */
export const TEARS = 1.08e10;

/** Volts over a gap, m, and how many times stronger the field is at the sharpest spot. */
export interface Gap {
  volts: number;
  wide: number;
  sharp: number;
}

/** How hard the plates pull at each other, Pa. */
export function pulls({ volts, wide }: Gap): number {
  return 0.5 * EMPTY * (volts / wide) ** 2;
}

/** How close to a spark it is: it comes at 1. */
export function strained({ volts, wide, sharp }: Gap): number {
  return (sharp * volts) / wide / TEARS;
}

/** The hardest that it can pull just before it sparks, Pa. */
export function hardest(sharp: number): number {
  return 0.5 * EMPTY * (TEARS / sharp) ** 2;
}
