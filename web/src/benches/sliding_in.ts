// A part with a ridge that falls into a groove, and slides to its place: the sums behind the test bench.

/** Gravity, m/s². */
const FALLS = 9.81;

/** A ridge and a groove alike. Lengths in metres. */
export interface Key {
  /** Half as wide as the groove is at its top. */
  half: number;
  /** How steep its sides are, degrees. */
  steep: number;
  /** How hard faces resist when they slide, as a share of what presses on them. */
  rubs: number;
}

/** Where a part comes to rest that is let go of `off` metres beside its place: there, on the slope if it rubs too hard, or on top of
 * the other part if it misses the groove. */
export function rests({ half, steep, rubs }: Key, off: number): "place" | "slope" | "top" {
  if (Math.abs(off) >= half) return "top";
  return off === 0 || Math.tan((steep * Math.PI) / 180) > rubs ? "place" : "slope";
}

/** How long it slides until it is in its place, s: a body on a slope that rubs. */
export function takes({ steep, rubs }: Key, off: number): number {
  const slope = (steep * Math.PI) / 180;
  const pull = FALLS * (Math.sin(slope) - rubs * Math.cos(slope));
  return pull > 0 ? Math.sqrt((2 * Math.abs(off)) / Math.cos(slope) / pull) : Infinity;
}

/** The share of parts that find their place if an arm lets go of them so far beside it, m, as a rule: a bell curve. */
export function found(key: Key, spread: number): number {
  if (rests(key, 0.5 * key.half) !== "place") return 0;
  return whole(key.half / spread / Math.SQRT2);
}

/** The error function (Abramowitz and Stegun 7.1.26), for positive numbers. */
function whole(x: number): number {
  const t = 1 / (1 + 0.3275911 * x);
  const sum = [0.254829592, -0.284496736, 1.421413741, -1.453152027, 1.061405429].reduceRight((rest, value) => (rest + value) * t, 0);
  return 1 - sum * Math.exp(-(x ** 2));
}

/** How far beside its place a part stays, m, if a speck of this size lies between one pair of the sloping faces. */
export function shifted({ steep }: Key, speck: number): number {
  return speck / (2 * Math.sin((steep * Math.PI) / 180));
}
