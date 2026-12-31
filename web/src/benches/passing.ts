// A valley with two passes, a right one and a wrong one: the sums behind the test bench for rare mistakes.

import { takes } from "./crossing";

/** How high both passes are above the valley, eV, and how warm it is, K. */
export interface Valley {
  right: number;
  wrong: number;
  kelvin: number;
}

/** How often something in the valley crosses each pass, 1/s. */
export function crosses({ right, wrong, kelvin }: Valley): { right: number; wrong: number } {
  return { right: 1 / takes(right, kelvin), wrong: 1 / takes(wrong, kelvin) };
}

/** The share that takes the wrong pass. */
export function errs(valley: Valley): number {
  const { right, wrong } = crosses(valley);
  return wrong / (right + wrong);
}

/** By how much the wrong pass has to be higher, eV, so that no larger share takes it. */
export function margin(kelvin: number, share: number): number {
  return 8.617333e-5 * kelvin * Math.log((1 - share) / share);
}

/** How high the land is at a place from -1.6 to 1.6: the valley is in the middle, the right pass at -0.8 and the wrong one at 0.8. */
export function land({ right, wrong }: Valley, at: number): number {
  const pass = at < 0 ? right : wrong;
  const beyond = Math.abs(at) / 0.8;
  // Up to the pass and down on the other side, further than the valley, and level at the end.
  const up = 0.5 - 0.5 * Math.cos(Math.PI * Math.min(beyond, 1));
  const down = 0.5 - 0.5 * Math.cos(Math.PI * Math.min(Math.max(beyond - 1, 0), 1));
  return pass * up - (pass + 0.35) * down;
}
