// How hard a small electric motor pushes, and when it sparks: the sums behind the test bench.

/** Vacuum permittivity, F/m. NIST, CODATA 2022, https://physics.nist.gov/cgi-bin/cuu/Value?ep0 */
const EMPTY = 8.8541878e-12;
/** Local field at breakdown for copper in vacuum. Applying it to 20–500 nm gaps
 * is an assumption. Descoeudres et al. (2009), Fig. 5, doi:10.1103/PhysRevSTAB.12.092001. */
export const TEARS = 1.08e10;

/** Volts over a gap, m, and how many times stronger the field is at the sharpest spot. */
export interface Gap {
  volts: number;
  wide: number;
  sharp: number;
}

// Square teeth four gaps wide, three high, eight gaps apart. Solve Laplace's
// equation between conductors at 0 and 1 V, wrapping at the edges. The field
// repeats after one pitch. Compare physics2/mechanics/motor.py (Codex, 2026).
function shear(shift: number, n: number): number {
  const width = 8 * n;
  const height = 7 * n;
  const u = new Float64Array(width * (height + 1));
  const free: number[] = [];
  for (let y = 0; y <= height; y++) {
    for (let x = 0; x < width; x++) {
      const i = x + width * y;
      if (y === 0 || (y <= 3 * n && x <= width / 2)) continue;
      if (y === height || (y >= 4 * n && (x - shift + width) % width <= width / 2)) u[i] = 1;
      else free.push(i);
    }
  }

  const left = (i: number) => u[i % width === 0 ? i + width - 1 : i - 1]!;
  const right = (i: number) => u[i % width === width - 1 ? i - width + 1 : i + 1]!;
  // Relax towards the mean of the four neighbours. Overstep to speed convergence.
  let worst = 1;
  while (worst > 1e-9) {
    worst = 0;
    for (const i of free) {
      const error = (left(i) + right(i) + u[i - width]! + u[i + width]!) / 4 - u[i]!;
      u[i] = u[i]! + 1.8 * error;
      worst = Math.max(worst, Math.abs(error));
    }
  }

  // Maxwell stress divided by flat plate pressure is twice Ex Ey in gap units.
  // Woodson & Melcher (1968), Electromechanical Dynamics, section 8.3.
  // https://ocw.mit.edu/ans7870/resources/woodson/textbook/emd_part2.pdf
  // Average along the middle of the gap, clear of the sharp corners.
  let sum = 0;
  for (let x = 0; x < width; x++) {
    const i = x + width * height / 2;
    const dx = ((right(i) - left(i)) * n) / 2;
    const dy = ((u[i + width]! - u[i - width]!) * n) / 2;
    sum += 2 * dx * dy;
  }
  return sum / width;
}

// Sample half a pitch at ten cells per gap, once when the bench opens.
// The ends vanish by symmetry. Leave the opposite half unpowered.
const intervals = 8;
const samples = [0];
function at(i: number): number {
  if (i === intervals) return 0;
  return (samples[i] ??= shear(5 * i, 10));
}

/** Shear at a given fraction of plate pressure, Pa. Four percent is a reference load. */
export function pushes({ volts, wide }: Gap, fraction = 0.04): number {
  return fraction * 0.5 * EMPTY * (volts / wide) ** 2;
}

/** The local field as a fraction of the assumed copper limit. */
export function strained(gap: Gap): number {
  return gap.volts / threshold(gap);
}

/** Supply voltage that would put the sharpest point at the assumed limit. */
export function threshold({ wide, sharp }: Gap): number {
  return (wide * TEARS) / sharp;
}

/** Reference load just below the field limit, without a supply limit. */
export function hardest(sharp: number): number {
  return pushes({ volts: TEARS / sharp, wide: 1, sharp });
}

/** Positive drive over a whole pitch. */
export function average(gap: Gap): number {
  // Trapezoidal integral. Both endpoints are zero, divide by the whole pitch.
  let sum = 0;
  for (let i = 1; i < intervals; i++) sum += at(i);
  return pushes(gap, sum / (2 * intervals));
}

/** Force at the current separation in pitches, including coasting. */
export function thrust(gap: Gap, ahead: number): number {
  const t = 2 * intervals * ahead;
  if (t <= 0 || t >= intervals) return 0;
  const i = Math.floor(t);
  return pushes(gap, at(i) * (1 - (t - i)) + at(i + 1) * (t - i));
}

export const supply = { least: 0.5, most: 60, step: 0.5 };

/** Best selectable setting strictly below the field limit. */
export function bestSetting(gap: Gap): number {
  const steps = threshold(gap) / supply.step;
  // Exclude exact threshold settings even if the conversion from nm rounds up.
  const below = Math.ceil(steps * (1 - 2 * Number.EPSILON)) - 1;
  return Math.min(supply.most, supply.step * below);
}
