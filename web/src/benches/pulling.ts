// How hard strips of alternating charge pull at a flat piece of diamond, and what is left without them: the sums behind the test
// bench for grips. The table comes from crates/apm-core/scripts/strips.py.

const VACUUM = 8.854e-12;
/** Attraction between diamond and diamond (Hamaker's constant), J. */
const HAMAKER = 2.96e-19;
/** Pull where clean faces touch, Pa. */
const TOUCHING = HAMAKER / (6 * Math.PI * 0.3e-9 ** 3);

/** Gap as a share of the distance from strip to strip, and the pull there, for ε₀·(volts / distance)². */
const PULLS: [gap: number, pull: number][] = [
  [0.05, 6.34],
  [0.1, 2.77],
  [0.15, 1.5],
  [0.2, 0.902],
  [0.3, 0.387],
  [0.5, 0.0936],
  [1, 0.0038],
];

/** A post with strips in its face. Lengths in metres. */
export interface Post {
  /** Between two strips. */
  volts: number;
  /** From the face to the part, kept open by tiny posts that take up this share of the face. */
  gap: number;
  touches: number;
  /** From the middle of one strip to the next. */
  pitch: number;
}

/** What the charges pull with, Pa. */
export function pull({ volts, gap, pitch }: Post): number {
  const at = gap / pitch;
  const found = PULLS.findIndex(([share]) => share >= at);
  const after = found < 0 ? PULLS.length - 1 : Math.max(1, found);
  const [[from, high], [to, low]] = [PULLS[after - 1]!, PULLS[after]!];
  // Between two entries, and beyond them, the pull falls by the same factor for the same step.
  const factor = high * (low / high) ** ((at - from) / (to - from));
  return factor * VACUUM * (volts / pitch) ** 2;
}

/** What still holds without charges, Pa: atoms attract each other across the gap, and more where posts touch. */
export function stays({ gap, touches }: Post): number {
  return HAMAKER / (6 * Math.PI * gap ** 3) + touches * TOUCHING;
}

/** The field between two strips, V/m, if half of the face is covered with them. */
export function field({ volts, pitch }: Post): number {
  return (2 * volts) / pitch;
}
