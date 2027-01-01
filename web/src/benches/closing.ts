// Sampled energies on fixed cuts, from row_closing.xyz and row_energies.txt.
import { pressed, type Way } from "./crossing";
import { rate } from "./valleys";

export interface Cut {
  label: string;
  /** Mean height of the two incoming carbons (Å) and energy (eV). */
  way: Way;
  rests: number[];
}

/** Assume the entire handle force reaches the pair. Count work in both directions. */
export function hills({ way, rests }: Cut, force: number) {
  const e = pressed(way, force).map(([, energy]) => energy);
  if (rests.length !== 3) return { first: Math.max(...e) - e[0]! };
  const middle = rests[1]!;
  const left = Math.max(...e.slice(0, middle + 1));
  const right = Math.max(...e.slice(middle));
  return { first: left - e[0]!, second: right - e[middle]!, back: left - e[middle]!, reopen: right - e.at(-1)! };
}

/** Two reversible bonds, initially open. The two nonzero decay rates have this sum and product.
 * The fraction with both shut starts at zero with zero slope and ends at ab/product. See row_rates.py. */
export function unfinished(a: number, b: number, r: number, s: number) {
  const sum = a + b + r + s;
  const product = a * b + s * (a + r);
  const fast = (sum + Math.sqrt(Math.max(0, sum ** 2 - 4 * product))) / 2;
  const slow = product / fast;
  const gap = fast - slow;
  const floor = s * (a + r) / product;
  return (t: number) => {
    if (!Number.isFinite(t)) return floor;
    const decay = Math.exp(-slow * t) * (1 + slow * (gap ? -Math.expm1(-gap * t) / gap : t));
    return floor + (1 - floor) * decay;
  };
}

export function needed(hill: ReturnType<typeof hills>, kelvin: number, missed: number): number | null {
  if (hill.second === undefined) return null;
  const a = rate(hill.first, kelvin);
  const b = rate(hill.second, kelvin);
  const late = unfinished(a, b, rate(hill.back, kelvin), rate(hill.reopen, kelvin));
  if (late(Infinity) >= missed) return Infinity;
  let [low, high] = [0, 1 / a + 1 / b];
  while (late(high) > missed) high *= 2;
  for (let i = 0; i < 48; i++) {
    const mid = (low + high) / 2;
    if (late(mid) > missed) low = mid;
    else high = mid;
  }
  return high;
}

/** On these paths the pair moves down throughout. A steady downward force can only help.
 * Estimate the least ideal push that would finish every complete path during contact. */
export function requiredPush(cuts: Cut[], kelvin: number, missed: number, contact: number): number {
  const complete = cuts.filter((cut) => cut.rests.length === 3);
  if (!complete.length || complete.some(({ way }) => way.some(([z], i) => i > 0 && z >= way[i - 1]![0]))) return Infinity;
  if (unfinished(rate(0, kelvin), rate(0, kelvin), 0, 0)(contact) >= missed) return Infinity;
  const fits = (force: number) => complete.every((cut) => needed(hills(cut, force), kelvin, missed)! <= contact);
  let [low, high] = [0, 1];
  while (!fits(high)) high *= 2;
  for (let i = 0; i < 24; i++) {
    const mid = (low + high) / 2;
    if (fits(mid)) high = mid;
    else low = mid;
  }
  return high;
}
