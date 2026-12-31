// An arm that swings from one place to another, and a small computer that corrects it on the way: the sums behind the test bench for
// controllers.

/** Bits that one arm's computer works with, and joints that it steers. */
export interface Controller {
  /** Corrections in one movement. None: the arm follows a fixed motion. */
  corrections: number;
  bits: number;
  joints: number;
  /** What one gate takes to switch, J. */
  gate: number;
}

/** Gates that switch for one correction of one joint: two multiplications, and as many sums. */
export function switches(bits: number): number {
  return 2 * 6 * bits ** 2 + 2 * 5 * bits;
}

/** What it takes to steer one movement, J. A fixed motion only needs to know which of two parts to take. */
export function takes({ corrections, bits, joints, gate }: Controller): number {
  return Math.max(10, corrections * joints * switches(bits)) * gate;
}

/** The way that the arm is meant to go, 0–1, at a share of the time: without a jerk at both ends. */
export function planned(share: number): number {
  const s = Math.min(1, Math.max(0, share));
  return s ** 3 * (10 - 15 * s + 6 * s ** 2);
}

/** The same way in three smaller ones, each begun half a swing after the one before, so that the swings that they start cancel out
 * (Singer and Seering, 1990). It takes an arm that swings at least one and a half times on its way. */
export function shaped(share: number, swings: number): number {
  const half = 0.5 / swings;
  const rest = 1 - 2 * half;
  return [0.25, 0.5, 0.25].reduce((sum, part, n) => sum + part * planned((share - n * half) / rest), 0);
}

/** How much of its swing an arm loses by itself. */
const RUBS = 0.04;

/** Where the shoulder has to go, so that the hand of an arm that swings `swings` times on its way goes along `plan`: ahead of it by as
 * much as the arm bends when it speeds up and slows down. */
export function ahead(plan: (share: number) => number, swings: number): (share: number) => number {
  const quick = 2 * Math.PI * swings;
  const step = 1e-3;
  return (share) => {
    const [before, here, after] = [plan(share - step), plan(share), plan(share + step)];
    const [speed, push] = [(after - before) / (2 * step), (after - 2 * here + before) / step ** 2];
    return here + push / quick ** 2 + (RUBS * speed) / quick;
  };
}

/** How hard corrections push at most. */
const [P, D] = [0.05, 0.4];

/** Where the arm really is at `steps` moments from the beginning to the end of its movement and half as long afterwards. It is an arm
 * that swings `swings` times within the movement when it is pushed, and carries a load that is heavier than planned by the share
 * `off`. `plan` is the way that its hand is meant to go, and `shoulder` the way that its shoulder goes. Corrections see where it is as
 * exactly as the bits allow, and push it from then on. */
export function moves({ corrections, bits }: Controller, swings: number, off: number, plan = planned, shoulder = plan, steps = 900): number[] {
  const stiff = (2 * Math.PI * swings) ** 2;
  const time = 1.5 / steps;
  const grain = 2 ** -bits;
  const places: number[] = [];
  let [place, speed, push, next] = [0, 0, 0, 0];
  let last = 0;
  for (let n = 0; n < steps; n++) {
    const at = n * time;
    if (corrections && at >= next && next < 1.5) {
      const seen = Math.round((plan(at) - place) / grain) * grain;
      // Against the error, and against how it changes. Whoever looks more rarely has to push more gently, or the arm swings itself up.
      const every = 1 / corrections;
      const rarely = every * Math.sqrt(stiff);
      push = stiff * (Math.min(0.9, P / rarely ** 2) * seen + (Math.min(1, D / rarely) * (seen - last)) / rarely);
      last = seen;
      next += every;
    }
    // The hand hangs on the shoulder like a weight on a spring, a little damped.
    const force = stiff * (shoulder(at) - place) - RUBS * Math.sqrt(stiff) * speed + push;
    speed += (force / (1 + off)) * time;
    place += speed * time;
    places.push(place);
  }
  return places;
}

/** How far the hand still swings to and fro after the end of its movement, as a share of the way. */
export function misses(places: number[]): number {
  return Math.max(...places.slice(Math.ceil((2 * places.length) / 3)).map((place) => Math.abs(place - 1)));
}
