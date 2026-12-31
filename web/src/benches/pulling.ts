// How hard a hand holds a flat piece of diamond, with bolts or with strips of alternating charge, and what is left when it lets go: the
// sums behind the test bench for grips, as in `strategy/grip.rs` of apm-core. The table comes from crates/apm-core/scripts/strips.py.

import type { Faces } from "./tearing";

const VACUUM = 8.854e-12;
/** Attraction between diamond and diamond (Hamaker's constant), J. */
const HAMAKER = 3.0e-19;
/** How near clean faces come to each other where they touch, m. */
const TOUCH = 0.3e-9;
/** Share of a hand with bolts that touches the part. */
const PADS = 0.02;
/** How much harder an edge is pulled than a spot of the same width in the middle. */
const EDGE = 1.12;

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

/** Atoms attract each other, even across a gap: the pull, and the work to take the faces apart. */
function clean(gap: number, share = 1): Faces {
  return { strength: (share * HAMAKER) / (6 * Math.PI * gap ** 3), energy: (share * HAMAKER) / (12 * Math.PI * gap ** 2) };
}

const both = (a: Faces, b: Faces): Faces => ({ strength: a.strength + b.strength, energy: a.energy + b.energy });

/** What still holds without charges: atoms attract each other across the gap, and more where posts touch. */
export function stays({ gap, touches }: Post): Faces {
  return both(clean(gap), clean(TOUCH, touches));
}

/** The same with charges. Their work is their pull, summed up over the way until it is gone. */
export function charged(post: Post): Faces {
  const step = 0.02 * post.pitch;
  let energy = 0;
  for (let gap = post.gap + 0.5 * step; gap < 2 * post.pitch; gap += step) energy += step * pull({ ...post, gap });
  return both(stays(post), { strength: pull(post), energy });
}

/** A hand with bolts, if this share of them is `broken`. Open, only its pads touch. `bolts` is a joint with bolts all over. */
export function latched(bolts: Faces, isShut: boolean, broken: number): Faces {
  const open = clean(TOUCH, PADS);
  const whole = isShut ? 1 - broken : 0;
  return { strength: open.strength + whole * (bolts.strength - open.strength), energy: open.energy + whole * (bolts.energy - open.energy) };
}

/** The pull that a hand bears, Pa, if a strip `flaw` metres wide at its edge does not touch. There, a crack begins. */
export function bearsFlaw({ strength, energy }: Faces, modulus: number, flaw: number): number {
  return Math.min(Math.sqrt((modulus * energy) / (Math.PI * flaw)) / EDGE, strength);
}

/** The field between two strips, V/m, if half of the face is covered with them. */
export function field({ volts, pitch }: Post): number {
  return (2 * volts) / pitch;
}
