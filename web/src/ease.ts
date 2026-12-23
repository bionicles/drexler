// Movement that settles.

/** The share of the remaining way to go after `dt` seconds, for a move that settles in about `time`. */
export function settle(dt: number, time: number): number {
  return 1 - Math.exp(-dt / time);
}

export function clamp(value: number, low: number, high: number): number {
  return Math.min(high, Math.max(low, value));
}

/** True if the viewer asked their system for less movement. */
export const calm = matchMedia("(prefers-reduced-motion: reduce)");
