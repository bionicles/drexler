// How gas creeps between two flat faces into a well, and how a membrane above it bulges: the sums behind the test bench.

/** Boltzmann's constant, J/K, the weight of one atomic unit, kg, and a warm room, K. */
const BOLTZMANN = 1.380649e-23;
const UNIT = 1.66054e-27;
const ROOM = 293;
/** The well: its radius and how deep it is, m. */
const RADIUS = 2e-6;
const DEEP = 0.5e-6;
/** How a sheet of graphene stretches, N/m, and how that makes a round one bulge (Koenig and others, 2011,
 * doi.org/10.1038/nnano.2011.123). */
const STRETCH = 340;
const ROUND = 3.09;

/** A gas: what one particle weighs, atomic units, and how thick it is, m. */
export interface Gas {
  name: string;
  weighs: number;
  thick: number;
}

/** Two faces, so many metres apart, that touch along so many metres between the gas and the well. */
export interface Seal {
  gap: number;
  wide: number;
}

/** How many cubic metres of gas a second creep into the well, at its pressure outside. Particles bounce from face to face. Where
 * there is no room for them, none gets through. */
export function creeps({ weighs, thick }: Gas, { gap, wide }: Seal): number {
  const room = gap - thick;
  if (room <= 0) return 0;
  const speed = Math.sqrt((8 * BOLTZMANN * ROOM) / (Math.PI * weighs * UNIT));
  const through = Math.min(1, (room / wide) * Math.log(1 + wide / room));
  return 0.25 * speed * 2 * Math.PI * RADIUS * room * through;
}

/** After how many seconds the well is two thirds full. */
export function fills(gas: Gas, seal: Seal): number {
  const flow = creeps(gas, seal);
  return flow ? (Math.log(3) * Math.PI * RADIUS ** 2 * DEEP) / flow : Infinity;
}

/** One entrance barrier in series with free flight. Use half the calculated energy as a sensitivity test.
 * Interpolate only within the computed grid of H-plane separations (supply.rs). */
export function activated(seconds: number, gap: number, barriers: [number, number][]): number | undefined {
  for (let i = 1; i < barriers.length; i++) {
    const [low, a] = barriers[i - 1]!;
    const [high, b] = barriers[i]!;
    const u = (gap - low) / (high - low);
    if (u >= -1e-10 && u <= 1 + 1e-10) {
      const joules = 0.5 * (a + u * (b - a)) * 1.602176634e-19;
      return seconds * Math.exp(joules / (BOLTZMANN * ROOM));
    }
  }
  return undefined;
}

/** How high the membrane bulges, m, if there are so many pascals more below it than above. */
export function bulges(pascals: number): number {
  return Math.cbrt((pascals * RADIUS ** 4) / (ROUND * STRETCH));
}
