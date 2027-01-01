// A gas over a face with one pocket, molecule by molecule: the sums behind the test bench for pockets. Lengths in nanometres, times
// in picoseconds and masses in daltons; energies in those units, and eV outside.

const EV = 96.485;
const BOLTZMANN = 0.0083145;
/** One step, and how fast heat gets in and out, 1/ps. */
const STEP = 0.005;
const FRICTION = 0.3;

/** Molecules of two kinds: acetylene, and a larger one that does not fit the pocket so well, like acetone. */
export const KINDS = [
  { mass: 26, size: 0.38, sticks: 0.02 * EV, fits: 1 },
  { mass: 58, size: 0.52, sticks: 0.035 * EV, fits: 0.55 },
] as const;

export interface Setting {
  kelvin: number;
  /** How strongly the pocket holds acetylene, eV. */
  holds: number;
}

/** Force from ½ k × penetration². The floor slopes at the pocket lip. */
export function wall(dx: number, y: number, radius: number): [number, number] {
  const width = 0.24;
  const shape = Math.exp(-((dx / width) ** 4));
  const slope = 4 * radius * shape * dx ** 3 / width ** 4;
  const normal = 6000 * Math.max(0, radius * (1 - shape) - y);
  return [-normal * slope, normal];
}

export class Gas {
  readonly kinds: number[];
  /** Where each molecule is and how fast it moves: x and y in turn. */
  readonly places: Float64Array;
  private readonly speeds: Float64Array;
  private forces: Float64Array;
  /** Picoseconds since the beginning, and in how many of them the pocket held each kind. */
  time = 0;
  private entered = 0;
  private last = -1;
  visits = 0;
  residence = 0;
  readonly held = [0, 0];

  constructor(
    readonly wide: number,
    readonly high: number,
    count: number,
    dirt: number,
    private readonly luck: () => number = Math.random,
  ) {
    this.kinds = Array.from({ length: count }, (_, n) => Number(n < dirt));
    this.places = new Float64Array(2 * count);
    this.speeds = new Float64Array(2 * count);
    this.forces = new Float64Array(2 * count);
    // On a grid with enough room, in any order.
    const columns = Math.floor(wide / 0.62);
    const spots = Array.from({ length: count }, (_, n) => n).sort(() => luck() - 0.5);
    spots.forEach((spot, n) => this.places.set([((spot % columns) + 0.5) * (wide / columns), 0.9 + 0.6 * Math.floor(spot / columns)], 2 * n));
  }

  /** The pocket is in the middle of the face, just below it, and as wide as one molecule. */
  get pocket(): [x: number, y: number] {
    return [0.5 * this.wide, 0.05];
  }

  private occupant(): number {
    const [x, y] = this.pocket;
    return this.kinds.findIndex((_, i) => Math.hypot(this.places[2 * i]! - x, this.places[2 * i + 1]! - y) < 0.22);
  }

  /** Which kind is in the pocket, if any. */
  get guest(): number | undefined {
    return this.kinds[this.occupant()];
  }

  /** Goes on by so many steps. */
  run(steps: number, setting: Setting): void {
    const { kinds, places, speeds } = this;
    this.pull(setting);
    for (let step = 0; step < steps; step++) {
      this.push(0.5 * STEP);
      for (let i = 0; i < places.length; i++) places[i]! += STEP * speeds[i]!;
      for (let n = 0; n < kinds.length; n++) places[2 * n] = (places[2 * n]! + this.wide) % this.wide;
      this.pull(setting);
      this.push(0.5 * STEP);
      // Heat comes and goes with the walls and the rest of the gas.
      const keeps = Math.exp(-FRICTION * STEP);
      for (let i = 0; i < speeds.length; i++) {
        const usual = Math.sqrt((BOLTZMANN * setting.kelvin) / KINDS[kinds[i >> 1]!]!.mass);
        speeds[i] = keeps * speeds[i]! + Math.sqrt(1 - keeps ** 2) * usual * this.normal();
      }
      this.time += STEP;
      const at = this.occupant();
      if (at !== this.last) {
        if (kinds[this.last] === 0) {
          this.residence += this.time - this.entered;
          this.visits++;
        }
        this.last = at;
        this.entered = this.time;
      }
      const guest = kinds[at];
      if (guest !== undefined) this.held[guest]! += STEP;
    }
  }

  /** How warm it is by the speed of its molecules, K. */
  get kelvin(): number {
    const energy = this.speeds.reduce((sum, speed, i) => sum + KINDS[this.kinds[i >> 1]!]!.mass * speed ** 2, 0);
    return energy / this.speeds.length / BOLTZMANN;
  }

  private push(time: number): void {
    for (let i = 0; i < this.speeds.length; i++) this.speeds[i]! += (time * this.forces[i]!) / KINDS[this.kinds[i >> 1]!]!.mass;
  }

  private pull({ holds }: Setting): void {
    const { kinds, places, wide, high } = this;
    const forces = this.forces.fill(0);
    const [px, py] = this.pocket;
    for (let a = 0; a < kinds.length; a++) {
      const [x, y] = [places[2 * a]!, places[2 * a + 1]!];
      const mine = KINDS[kinds[a]!]!;
      // The pocket is a well as wide as a molecule.
      const [dx, dy] = [x - px, y - py];
      const depth = holds * mine.fits * EV * Math.exp(-(dx ** 2 + dy ** 2) / (2 * WELL ** 2));
      forces[2 * a]! -= (depth * dx) / WELL ** 2;
      forces[2 * a + 1]! -= (depth * dy) / WELL ** 2;
      // The face and the lid push back, softly over the last tenth of a nanometre. Above the pocket, there is no face.
      const [side, up] = wall(dx, y, 0.5 * mine.size);
      forces[2 * a]! += side;
      forces[2 * a + 1]! += up;
      if (y < py - 0.05) forces[2 * a + 1]! += 6000 * (py - 0.05 - y);
      if (y > high) forces[2 * a + 1]! -= 6000 * (y - high);
      for (let b = a + 1; b < kinds.length; b++) {
        let across = x - places[2 * b]!;
        across -= wide * Math.round(across / wide);
        const up = y - places[2 * b + 1]!;
        const other = KINDS[kinds[b]!]!;
        const size = 0.5 * (mine.size + other.size);
        const far = across ** 2 + up ** 2;
        if (far > (2.5 * size) ** 2) continue;
        const near = (size ** 2 / far) ** 3;
        const force = (24 * Math.sqrt(mine.sticks * other.sticks) * (2 * near ** 2 - near)) / far;
        forces[2 * a]! += force * across;
        forces[2 * a + 1]! += force * up;
        forces[2 * b]! -= force * across;
        forces[2 * b + 1]! -= force * up;
      }
    }
  }

  private normal(): number {
    return Math.sqrt(-2 * Math.log(1 - this.luck())) * Math.cos(2 * Math.PI * this.luck());
  }
}

/** How wide the well of the pocket is, nm. */
const WELL = 0.13;
