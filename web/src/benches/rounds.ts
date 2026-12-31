// A chamber in which four arms put 27 parts together, again and again: the sums behind its test bench.

export const PARTS = 27;
export const ARMS = 4;

/** The chance that a whole round goes well, if one part in so many goes wrong. */
export function well(one: number): number {
  return (1 - 1 / one) ** PARTS;
}

/** What so many rounds without a mistake tell: at most one part in so many goes wrong, as sure as 19 times out of 20. */
export function tells(rounds: number): number {
  return (rounds * PARTS) / 3;
}

/** How hard a part pulls at its hand, Pa, if so many are placed a second. Each arm goes there and back over `way` metres, without a
 * jerk, and the part is `size` metres long and weighs `density` kg/m³. */
export function tugs(rate: number, way: number, size: number, density: number): number {
  const there = ARMS / rate / 2;
  // The greatest push of a movement that begins and ends at rest: 10/√3 of what its way and time give.
  return density * size * (10 / Math.sqrt(3)) * (way / there ** 2);
}
