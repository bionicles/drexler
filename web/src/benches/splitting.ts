// How far a crack runs ahead of a blade between two plates that hold each other: the sums behind the test bench.

/** Two plates alike, and what is pushed between them. Lengths in metres. */
export interface Split {
  /** How stiffly a plate bends, Pa: Young's modulus for a plate that cannot narrow. */
  modulus: number;
  plate: number;
  blade: number;
}

/** How far the crack runs ahead of the blade if the faces hold each other with so many J/m²: where bending the plates on along the
 * crack gives back as much as opening it takes (Maszara and others, 1988, doi.org/10.1063/1.342443). */
export function crack({ modulus, plate, blade }: Split, energy: number): number {
  return ((3 * modulus * plate ** 3 * blade ** 2) / (16 * energy)) ** 0.25;
}

/** What the faces hold each other with, J/m², if the crack is that long. */
export function holds({ modulus, plate, blade }: Split, long: number): number {
  return (3 * modulus * plate ** 3 * blade ** 2) / (16 * long ** 4);
}

/** How hard the plates are stretched on their outside where they bend most, Pa. That does not depend on the blade: a strong joint in
 * thin plates breaks the plates. */
export function strains({ modulus, plate }: Split, energy: number): number {
  return Math.sqrt((3 * modulus * energy) / plate);
}

/** How wide the gap is so far behind the tip of the crack, m: each plate bends like a board that is held at one end, and beyond the
 * blade it goes on straight. */
export function gap(blade: number, long: number, behind: number): number {
  if (behind <= 0) return 0;
  const share = behind / long;
  return blade * (share < 1 ? 0.5 * share ** 2 * (3 - share) : 1 + 1.5 * (share - 1));
}

/** How bright light comes back from a gap, 0–1, if it is so many metres wide: dark where nothing is open. `blur` is by how much
 * the gap differs within one point of the picture; where that is much, all is evenly grey. */
export function shine(wide: number, wave: number, blur: number): number {
  const seen = Math.max(0, 1 - (2 * blur) / wave);
  return 0.5 - 0.5 * seen * Math.cos((4 * Math.PI * wide) / wave);
}
