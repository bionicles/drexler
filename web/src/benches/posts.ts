// A small hand holds a piece of diamond, and is pulled off: once told to hold, and once told to let go. It has bolts that slide shut, or
// strips with charges.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { duration, length, percent, quantity, rounded } from "../format";
import { bench, choice, moving, plot, slider, type Paper } from "./bench";
import { bearsFlaw, charged, field, latched, type Post, stays } from "./pulling";

/** The hand comes down, is told what to do, and is pulled up, s. Then it is the other way's turn. */
const DOWN = 1;
const PULLS = 3;
const RESTS = 1;
const ROUND = DOWN + PULLS + RESTS;
/** Clean faces lose electrons in fields of some 10¹⁰ V/m. One stays far below, V/m. */
const STRONGEST = 1e9;

export function posts({ hands, samples: { joints, modulus } }: Facts): HTMLElement {
  let needed = hands[0]![1];
  const bolts = joints.at(-1)!.faces;
  let post: Post = { volts: 15, gap: 10e-9, touches: 5e-4, pitch: 100e-9 };
  let [hasBolts, broken, flaw] = [true, 0, 1e-3];
  const strength = (on: boolean) => bearsFlaw(hasBolts ? latched(bolts, on, broken) : on ? charged(post) : stays(post), modulus, flaw);

  /** Which way is tried, how far the pull has got, 0–1 of the largest one, and whether it still holds. */
  const at = (seconds: number) => {
    const on = !seconds || seconds % (2 * ROUND) < ROUND;
    const turn = seconds ? seconds % ROUND : DOWN + 0.45 * PULLS;
    const largest = 1.15 * strength(true);
    const force = (Math.min(Math.max(turn - DOWN, 0), PULLS) / PULLS) * largest;
    return { on, turn, force, holds: force < strength(on), largest };
  };
  const picture = moving("A hand on a spring holds a block of diamond, until it is pulled too hard", 0.7, (paper, seconds) => pulling(paper, hasBolts ? null : post, at(seconds), flaw));
  const chart = moving("Breaking stress while holding and after release", 0.5, (paper) => record(paper, strength, needed));

  const [on, off, between, does, note] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    const [most, least] = [strength(true), strength(false)];
    write(on, quantity(most, "Pa", 3));
    write(off, quantity(least, "Pa", 3));
    write(between, quantity(needed, "Pa", 4));
    write(does, most < needed ? "No, it is too weak" : most < 2 * least ? "It holds, but hardly lets go" : `Yes: ${rounded(most / least)} times as strong as when it lets go`);
    write(
      note,
      hasBolts
        ? "The enlarged bolts slide under the edges of their slots. Their actual spacing is 11 nanometres."
        : field(post) > STRONGEST
          ? "In such a field, sparks may fly from one strip to the next."
          : "The gap and the strips are drawn far too large.",
    );
  };
  const latch = make(
    "div.mixer.named",
    {},
    slider("Broken bolts", { least: 0, most: 0.95, step: 0.01, value: broken }, (value) => percent((broken = value)), () => renew()),
  );
  const strips = make(
    "div.mixer.named",
    { hidden: "" },
    slider("Voltage between two strips", { least: 0, most: 60, step: 1, value: post.volts }, (value) => `${(post = { ...post, volts: value }).volts} V`, () => renew()),
    slider("Gap between hand and part", { least: 2, most: 30, step: 1, value: 1e9 * post.gap }, (value) => length((post = { ...post, gap: value / 1e9 }).gap), () => renew()),
  );
  const box = bench(
    "Rehearsed",
    "We simulated one bolt breaking and calculated the pull of charged strips. How well either grip works after a million uses remains unknown.",
    choice("Grip mechanism", ["Sliding bolts", "Charged strips"], (index) => {
      hasBolts = !index;
      latch.hidden = !hasBolts;
      strips.hidden = hasBolts;
      renew();
    }),
    choice("Time for a car", hands.map(([seconds]) => duration(seconds)), (index) => {
      needed = hands[index]![1];
      renew();
    }),
    picture,
    note,
    make(
      "div.mixer.named",
      {},
      slider("Width of the unbonded edge", { least: -8, most: -2, step: 0.1, value: Math.log10(flaw) }, (value) => length((flaw = 10 ** value)), () => renew()),
    ),
    latch,
    strips,
    plot(chart, "Breaking stress (Pa)", "Gripper state", "Each tick is ten times the last. The dashed line marks the required grip."),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Holding strength"), on),
      make("div", {}, make("dt", {}, "Residual grip after release"), off),
      make("div", {}, make("dt", {}, "Required at this pace"), between),
      make("div", {}, make("dt", {}, "Does it hold, and let go?"), does),
    ),
  );
  renew();
  return box;
}

type State = { on: boolean; turn: number; force: number; holds: boolean; largest: number };

/** With charged strips, or with bolts if there is no `post`. */
function pulling({ pen, width, height, colour }: Paper, post: Post | null, { on, turn, force, holds, largest }: State, flaw: number): void {
  const middle = 0.5 * width;
  const table = 0.93 * height;
  const block = 0.24 * height;
  const wide = 0.44 * width;
  const gap = post ? Math.min(0.09, 0.012 + 0.03 * Math.sqrt(post.gap / 10e-9)) * height : 0;
  // The spring stretches with the pull. When the post comes off, it jumps up.
  const stretch = holds ? (force / largest) * 0.1 * height : 0;
  const away = turn < DOWN ? Math.max(0, 1 - turn / (0.6 * DOWN)) * 0.16 * height : holds ? 0 : (post ? 0.1 : 0.16) * height;
  const face = table - block - gap - away;
  const thick = 0.13 * height;
  pen.lineWidth = 1.5;
  pen.strokeStyle = colour("outline");
  const box = (x: number, y: number, w: number, h: number, fill: string) => {
    pen.fillStyle = fill;
    pen.fillRect(x, y, w, h);
    pen.strokeRect(x, y, w, h);
  };
  box(0.04 * width, table, 0.92 * width, 0.05 * height, colour("line"));
  box(middle - 0.6 * wide, table - block, 1.2 * wide, block, colour("teal"));
  box(middle - 0.5 * wide, face - thick, wide, thick, colour("line"));
  const shut = on ? Math.min(1, Math.max(0, (turn / DOWN - 0.6) / 0.4)) : 0;
  if (post) charges(shut > 0 && post.volts > 0);
  else bolted();

  // Each slot is wide on its left, where the head of a bolt goes in, and narrow on its right. There, one looks at the lip behind the neck.
  function bolted(): void {
    const count = 5;
    const each = wide / count;
    const [lip, deep, head, neck] = [0.045 * height, 0.13 * height, 0.045 * height, 0.12 * each];
    for (let n = 0; n < count; n++) {
      const x = middle - 0.5 * wide + (n + 0.06) * each;
      pen.fillStyle = colour("paper");
      pen.fillRect(x, table - block, 0.44 * each, deep);
      pen.fillRect(x, table - block + lip, 0.88 * each, deep - lip);
      const at = x + 0.22 * each + shut * 0.44 * each;
      const torn = on && !holds;
      pen.fillStyle = colour("coral");
      // If it is pulled too hard, the necks break, and the heads stay behind.
      const low = torn ? table - block : face;
      pen.fillRect(at - 0.18 * each, low + lip + 3, 0.36 * each, head);
      if (torn) pen.fillRect(at - 0.5 * neck, low + 0.6 * lip, neck, 0.4 * lip + 4);
      pen.fillRect(at - 0.5 * neck, face, neck, torn ? 0.3 * lip : lip + 4);
    }
  }

  function charges(charged: boolean): void {
    if (!post) return;
    // Tiny posts keep the gap open.
    pen.fillStyle = colour("outline");
    for (const side of [-0.47, -0.16, 0.16, 0.47]) pen.fillRect(middle + side * wide - 1.5, face, 3, gap);
    // The strips, charged in turn, and field lines between them that run through the part.
    const strips = 8;
    const each = wide / strips;
    pen.textAlign = "center";
    pen.textBaseline = "middle";
    pen.font = `600 13px ${getComputedStyle(pen.canvas).fontFamily}`;
    for (let n = 0; n < strips; n++) {
      const x = middle - 0.5 * wide + (n + 0.25) * each;
      pen.fillStyle = charged ? colour(n % 2 ? "coral" : "mustard") : colour("quiet");
      pen.fillRect(x, face - 0.045 * height, 0.5 * each, 0.045 * height);
      if (!charged) continue;
      pen.fillStyle = colour("ink");
      pen.fillText(n % 2 ? "–" : "+", x + 0.25 * each, face - 0.075 * height);
      if (n === strips - 1 || away > 0.05 * height) continue;
      pen.strokeStyle = colour("paper");
      pen.lineWidth = 1.5;
      pen.beginPath();
      pen.arc(x + 0.75 * each, face + 0.5 * gap, 0.5 * each, 0.12 * Math.PI, 0.88 * Math.PI);
      pen.stroke();
    }
  }
  // The spring that pulls.
  const [from, to] = [face - thick, 0.05 * height - 0.3 * stretch];
  pen.strokeStyle = colour("ink");
  pen.lineWidth = 2;
  pen.beginPath();
  pen.moveTo(middle, from);
  const turns = 9;
  for (let n = 1; n < 2 * turns; n++) pen.lineTo(middle + (n % 2 ? 9 : -9), from + ((to - from) * n) / (2 * turns));
  pen.lineTo(middle, to);
  pen.stroke();
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textAlign = "left";
  pen.fillStyle = colour("ink");
  pen.fillText(on ? "Hold" : "Let go", 8, 14);
  const edge = middle - 0.5 * wide;
  pen.strokeStyle = colour("ink");
  pen.beginPath();
  pen.moveTo(4, face - 5);
  pen.lineTo(edge, face);
  pen.lineTo(edge - 6, face - 4);
  pen.stroke();
  pen.fillText("Edge gap", 3, face - 26, edge - 6);
  pen.fillText(length(flaw), 3, face - 11, edge - 6);
}

/** Compare both limits even before the animated pull reaches either one. */
function record({ pen, width, height, colour }: Paper, strength: (on: boolean) => number, needed: number): void {
  const values = [strength(true), strength(false)];
  const low = Math.floor(Math.log10(Math.min(...values, needed)));
  const high = Math.ceil(Math.log10(Math.max(...values, needed)));
  const bottom = height - 25;
  const up = (value: number) => bottom - (Math.log10(value) - low) / (high - low) * (bottom - 22);
  pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textAlign = "right";
  pen.lineWidth = 1;
  for (let power = low; power <= high; power++) {
    const y = up(10 ** power);
    pen.fillStyle = colour("quiet");
    pen.fillText(quantity(10 ** power, ""), 68, y + 4, 65);
    pen.fillStyle = colour("line");
    pen.fillRect(75, y, width - 75, 1);
  }
  pen.setLineDash([5, 4]);
  pen.strokeStyle = colour("ink");
  pen.beginPath();
  pen.moveTo(75, up(needed));
  pen.lineTo(width, up(needed));
  pen.stroke();
  pen.setLineDash([]);
  pen.textAlign = "center";
  values.forEach((value, index) => {
    const x = 75 + (index + 0.5) * (width - 75) / 2;
    pen.fillStyle = colour(index ? "teal" : "coral");
    pen.fillRect(x - 16, up(value), 32, bottom - up(value));
    pen.beginPath();
    pen.arc(x, up(value), 5, 0, 2 * Math.PI);
    pen.fill();
    pen.stroke();
    pen.fillStyle = colour("ink");
    pen.fillText(index ? "Let go" : "Hold", x, bottom + 18);
  });
}
