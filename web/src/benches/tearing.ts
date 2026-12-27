// What joints bear, at every size: the sums behind the test bench. The numbers come from
// crates/apm-core/scripts/tear_joints.py.

import type { Samples } from "../engine";

/** Pulled straight, or lifted at one edge. */
export type Way = "pull" | "lift";

/** One way to load a joint (see the script). Forces are in strength times area, openings in those where faces pull hardest. */
interface Load {
  /** What a long joint bears, times the root of its length in crack lengths. */
  crack: number;
  peaks: number[];
  /** For every second size: how joints open. */
  films: { force: number[]; open: number[][]; back: number[][] }[];
}

/** What the script writes. */
export interface Tearing {
  /** Thickness of a block, in lengths. */
  tall: number;
  /** Lengths of joints, in crack lengths. */
  ratios: number[];
  loads: Record<Way, Load>;
}

export type Faces = Samples["joints"][number]["faces"];

/** Joints much longer than this open as a crack, m. */
export const crackLength = (faces: Faces, modulus: number) => (modulus * faces.energy) / faces.strength ** 2;

/** The pull that a joint so many metres long bears at most, spread over all of it, Pa. */
export function bears(tearing: Tearing, load: Way, faces: Faces, modulus: number, metres: number): number {
  const { peaks, crack } = tearing.loads[load];
  const { ratios } = tearing;
  const ratio = metres / crackLength(faces, modulus);
  if (ratio >= ratios.at(-1)!) return (faces.strength * crack) / Math.sqrt(ratio);
  const after = Math.max(1, ratios.findIndex((other) => other > ratio));
  const [from, to] = [ratios[after - 1]!, ratios[after]!];
  const share = Math.max(0, Math.log(ratio / from) / Math.log(to / from));
  return faces.strength * peaks[after - 1]! ** (1 - share) * peaks[after]! ** share;
}
