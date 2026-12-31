// How far sliders get until they fail: the sums behind the test bench for wear.

/** How uneven the ends of alike sliders are: at 1 they fail by pure chance, and the larger it is, the more all fail together. */
const EVEN = 2;

/** How far a slider gets, m, if half of all get so far (Weibull's law). `luck` from 0 to 1 says how good it is. */
export function fails(half: number, luck: number): number {
  return half * (Math.log(1 / (1 - luck)) / Math.LN2) ** (1 / EVEN);
}

/** The share that has failed after so many metres. */
export function failed(half: number, metres: number): number {
  return 1 - 2 ** -((metres / half) ** EVEN);
}

/** What rubbing gives off on each square metre, W, if faces resist with so many pascals at so many metres a second. */
export function heats(resists: number, speed: number): number {
  return resists * speed;
}
