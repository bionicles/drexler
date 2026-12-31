// A small post with charged strips in its face holds a piece of diamond, and is pulled off: once switched on, and once switched off.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { length, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { field, type Post, pull, stays } from "./pulling";

/** The post comes down, is switched, and is pulled up, s. Then it is the other way's turn. */
const DOWN = 1;
const PULLS = 3;
const RESTS = 1;
const ROUND = DOWN + PULLS + RESTS;
/** Clean faces lose electrons in fields of some 10¹⁰ V/m. One stays far below, V/m. */
const STRONGEST = 1e9;

export function posts({ questions }: Facts): HTMLElement {
  const needed = (questions.find(({ id }) => id === "grip")!.limit as { AtLeast: number }).AtLeast;
  let post: Post = { volts: 15, gap: 10e-9, touches: 5e-4, pitch: 100e-9 };
  const strength = (on: boolean) => stays(post) + (on ? pull(post) : 0);

  /** Which way is tried, how far the pull has got, 0–1 of the largest one, and whether it still holds. */
  const at = (seconds: number) => {
    const on = !seconds || seconds % (2 * ROUND) < ROUND;
    const turn = seconds ? seconds % ROUND : DOWN + 0.45 * PULLS;
    const largest = 1.15 * strength(true);
    const force = (Math.min(Math.max(turn - DOWN, 0), PULLS) / PULLS) * largest;
    return { on, turn, force, holds: force < strength(on), largest };
  };
  const picture = moving("A post on a spring holds a block of diamond, until it is pulled too hard", 0.7, (paper, seconds) => pulling(paper, post, at(seconds)));
  const chart = moving("The pull on the post over time, switched on and switched off", 0.42, (paper, seconds) => record(paper, at(seconds), strength, needed));

  const [on, off, between, does, note] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    const [most, least] = [strength(true), strength(false)];
    write(on, quantity(most, "Pa"));
    write(off, quantity(least, "Pa"));
    write(between, quantity(field(post), "V/m"));
    write(does, most < needed ? `No: arms need ${quantity(needed, "Pa")}` : most < 2 * least ? "It holds, but hardly lets go" : `Yes: ${rounded(most / least)} times as strong as switched off`);
    write(note, field(post) > STRONGEST ? "In such a field, sparks may fly from one strip to the next." : "The gap and the strips are drawn far too large.");
  };
  const box = bench(
    "Rehearsed",
    "The pull of the charges is calculated from their field, and what is left without them from the attraction between clean faces. What charges that stay behind in the part do is what the experiment would find out.",
    picture,
    note,
    make(
      "div.mixer.named",
      {},
      slider("Voltage between two strips", { least: 0, most: 60, step: 1, value: post.volts }, (value) => `${(post = { ...post, volts: value }).volts} V`, () => renew()),
      slider("Gap between hand and part", { least: 2, most: 30, step: 1, value: 1e9 * post.gap }, (value) => length((post = { ...post, gap: value / 1e9 }).gap), () => renew()),
      slider("Of the face, posts that keep it open touch", { least: -5, most: -2, step: 0.1, value: Math.log10(post.touches) }, (value) => `${rounded(1e4 * (post = { ...post, touches: 10 ** value }).touches)} in 10,000`, () => renew()),
    ),
    chart,
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Switched on, it bears"), on),
      make("div", {}, make("dt", {}, "Switched off, it still bears"), off),
      make("div", {}, make("dt", {}, "Field between the strips"), between),
      make("div", {}, make("dt", {}, "Does it hold, and let go?"), does),
    ),
  );
  renew();
  return box;
}

type State = { on: boolean; turn: number; force: number; holds: boolean; largest: number };

function pulling({ pen, width, height, colour }: Paper, post: Post, { on, turn, force, holds, largest }: State): void {
  const middle = 0.5 * width;
  const table = 0.93 * height;
  const block = 0.24 * height;
  const wide = 0.44 * width;
  const gap = Math.min(0.09, 0.012 + 0.03 * Math.sqrt(post.gap / 10e-9)) * height;
  // The spring stretches with the pull. When the post comes off, it jumps up.
  const stretch = holds ? (force / largest) * 0.1 * height : 0;
  const away = turn < DOWN ? (1 - turn / DOWN) * 0.16 * height : holds ? 0 : 0.1 * height;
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
  // Tiny posts keep the gap open.
  pen.fillStyle = colour("outline");
  for (const side of [-0.47, -0.16, 0.16, 0.47]) pen.fillRect(middle + side * wide - 1.5, face, 3, gap);
  // The strips, charged in turn, and field lines between them that run through the part.
  const strips = 8;
  const each = wide / strips;
  pen.textAlign = "center";
  pen.textBaseline = "middle";
  pen.font = `600 13px ${getComputedStyle(pen.canvas).fontFamily}`;
  const charged = on && turn > 0.6 * DOWN && post.volts > 0;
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
  pen.fillText(on ? "Switched on" : "Switched off", 8, 14);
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
    pen.fillText(on ? "Switched on" : "Switched off", left + (n + 0.5) * each, bottom + 13);
  });
  pen.fillStyle = colour("ink");
  pen.textAlign = "right";
  pen.fillText("Arms need this", right, up(needed) - 9);
}
