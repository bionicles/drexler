// A small hand holds a piece of diamond, and is pulled off: once told to hold, and once told to let go. It has bolts that slide shut, or
// strips with charges.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { length, percent, quantity, rounded } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { bearsFlaw, charged, field, latched, type Post, stays } from "./pulling";

/** The hand comes down, is told what to do, and is pulled up, s. Then it is the other way's turn. */
const DOWN = 1;
const PULLS = 3;
const RESTS = 1;
const ROUND = DOWN + PULLS + RESTS;
/** Clean faces lose electrons in fields of some 10¹⁰ V/m. One stays far below, V/m. */
const STRONGEST = 1e9;

export function posts({ questions, samples: { joints, modulus } }: Facts): HTMLElement {
  const needed = (questions.find(({ id }) => id === "grip")!.limit as { AtLeast: number }).AtLeast;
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
  const picture = moving("A hand on a spring holds a block of diamond, until it is pulled too hard", 0.7, (paper, seconds) => pulling(paper, hasBolts ? null : post, at(seconds)));
  const chart = moving("The pull on the hand over time, told to hold and told to let go", 0.42, (paper, seconds) => record(paper, at(seconds), strength, needed));

  const [on, off, between, does, note] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    const [most, least] = [strength(true), strength(false)];
    write(on, quantity(most, "Pa"));
    write(off, quantity(least, "Pa"));
    write(between, quantity(needed, "Pa"));
    write(does, most < needed ? "No, it is too weak" : most < 2 * least ? "It holds, but hardly lets go" : `Yes: ${rounded(most / least)} times as strong as when it lets go`);
    write(
      note,
      hasBolts
        ? "Drawn far too large, and cut through the middle: a bolt goes down where its slot is wide, and slides under the lips. In truth, there is one every 11 nanometres."
        : field(post) > STRONGEST
          ? "In such a field, sparks may fly from one strip to the next."
          : "The gap and the strips are drawn far too large.",
    );
  };
  const latch = make(
    "div.mixer.named",
    {},
    slider("Of its bolts, so many are broken", { least: 0, most: 0.95, step: 0.01, value: broken }, (value) => percent((broken = value)), () => renew()),
  );
  const strips = make(
    "div.mixer.named",
    { hidden: "" },
    slider("Voltage between two strips", { least: 0, most: 60, step: 1, value: post.volts }, (value) => `${(post = { ...post, volts: value }).volts} V`, () => renew()),
    slider("Gap between hand and part", { least: 2, most: 30, step: 1, value: 1e9 * post.gap }, (value) => length((post = { ...post, gap: value / 1e9 }).gap), () => renew()),
  );
  const box = bench(
    "Rehearsed",
    "One bolt was pulled until it broke in a simulation of its atoms, and all else is calculated from that, and from the field of the charges. How a hand holds after a million times is what the experiment would find out.",
    choice("The hand holds with", ["Bolts, as in the joints", "Charged strips"], (index) => {
      hasBolts = !index;
      latch.hidden = !hasBolts;
      strips.hidden = hasBolts;
      renew();
    }),
    picture,
    note,
    make(
      "div.mixer.named",
      {},
      slider("At the edge, a spot does not touch, so wide", { least: -8, most: -2, step: 0.1, value: Math.log10(flaw) }, (value) => length((flaw = 10 ** value)), () => renew()),
    ),
    latch,
    strips,
    chart,
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Told to hold, it bears"), on),
      make("div", {}, make("dt", {}, "Told to let go, it still bears"), off),
      make("div", {}, make("dt", {}, "Arms need, for a car in 30 seconds"), between),
      make("div", {}, make("dt", {}, "Does it hold, and let go?"), does),
    ),
  );
  renew();
  return box;
}

type State = { on: boolean; turn: number; force: number; holds: boolean; largest: number };

/** With charged strips, or with bolts if there is no `post`. */
function pulling({ pen, width, height, colour }: Paper, post: Post | null, { on, turn, force, holds, largest }: State): void {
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
}

/** What the scale shows: both pulls side by side, up to where the post came off. */
function record({ pen, width, height, colour }: Paper, now: State, strength: (on: boolean) => number, needed: number): void {
  const [left, right, top, bottom] = [70, width - 8, 12, height - 22];
  const most = 1.15 * Math.max(now.largest / 1.15, needed);
  const up = (pull: number) => bottom - (pull / most) * (bottom - top);
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  pen.lineWidth = 1;
  pen.strokeStyle = colour("line");
  pen.beginPath();
  pen.moveTo(left, bottom);
  pen.lineTo(right, bottom);
  pen.stroke();
  pen.fillStyle = colour("quiet");
  pen.textAlign = "right";
  pen.fillText("0", left - 6, bottom);
  pen.fillText(quantity(needed, "Pa"), left - 6, up(needed));
  pen.strokeStyle = colour("ink");
  pen.setLineDash([5, 4]);
  pen.beginPath();
  pen.moveTo(left, up(needed));
  pen.lineTo(right, up(needed));
  pen.stroke();
  pen.setLineDash([]);
  const each = (right - left) / 2;
  [true, false].forEach((on, n) => {
    const start = left + n * each + 0.06 * each;
    const across = (pull: number) => start + (pull / now.largest) * 0.86 * each;
    // While one is tried, the other shows what it did the last time.
    const shown = now.on === on ? Math.min(now.force, strength(on)) : strength(on);
    pen.globalAlpha = now.on === on ? 1 : 0.45;
    pen.strokeStyle = colour("coral");
    pen.lineWidth = 2.5;
    pen.beginPath();
    pen.moveTo(start, bottom);
    pen.lineTo(across(shown), up(shown));
    if (now.on !== on || !now.holds) pen.lineTo(across(shown), bottom);
    pen.stroke();
    pen.globalAlpha = 1;
    pen.fillStyle = colour(now.on === on ? "ink" : "quiet");
    pen.textAlign = "center";
    pen.fillText(on ? "Hold" : "Let go", left + (n + 0.5) * each, bottom + 13);
  });
  pen.fillStyle = colour("ink");
  pen.textAlign = "right";
  pen.fillText("Arms need this", right, up(needed) - 9);
}
