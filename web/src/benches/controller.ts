// The smallest arm carries a part from one side to the other. With a fixed motion, or with a small computer that corrects it?

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, percent, quantity } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { between } from "./drawing";
import { ahead, type Controller, misses, moves, planned, shaped, takes } from "./steering";

/** One movement takes so long in the picture, s. The film goes on for half as long, and then rests. */
const TAKES = 2.4;
const RESTS = 0.8;
/** How far a hand may still be off when it lets go: a shelf or a seat catches a part that is no further off, as a share of the way. */
const CAUGHT = 0.01;

export function controller({ questions }: Facts): HTMLElement {
  const limit = (questions.find(({ id }) => id === "control")!.limit as { AtMost: number }).AtMost;
  let steering: Controller = { corrections: 0, bits: 12, joints: 4, gate: 1e-17 };
  let [swings, off, fits, leads] = [1.6, 0.1, false, false];
  let way: number[] = [];
  let since = 0;
  let now = 0;
  const plan = (share: number) => (fits ? shaped(share, swings) : planned(share));

  /** The share of the movement that has passed: up to 1.5, for the hand goes on swinging. */
  const at = (seconds: number) => (calm.matches ? 1 : Math.min(1.5, ((seconds - since) % (1.5 * TAKES + RESTS)) / TAKES));
  const picture = moving("An arm carries a part from the left to the right. A ring shows where it is meant to be", 0.62, (paper, seconds) => {
    now = seconds;
    const share = at(seconds);
    arm(paper, between(way, (share / 1.5) * (way.length - 1)), plan(share), share);
  });
  const chart = moving("Where the hand is over time, and where it is meant to be", 0.42, (paper) => record(paper, way, plan, at(now)));
  const [swing, energy, verdict, gates] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    way = moves(steering, swings, off, plan, leads ? ahead(plan, swings) : plan);
    since = now;
    const missed = misses(way);
    const needs = takes(steering);
    write(swing, `${percent(missed)} of the way: ${missed <= CAUGHT ? "a seat catches that" : "too far for a seat"}`);
    write(gates, count(needs / steering.gate));
    write(energy, quantity(needs, "J"));
    write(verdict, needs <= limit ? "Yes" : `No: it may use ${quantity(limit, "J")}`);
  };
  const box = bench(
    "Computed",
    "This arm swings in one way only, and real ones in several. How large the smallest circuit is that does this, and what its gates take, is what the experiment would find out: here, each correction of a joint is two multiplications and two sums.",
    choice("Its motion is", ["Smooth", "Fit for the arm"], (index) => {
      fits = index === 1;
      renew();
    }),
    choice("The shoulder goes", ["With the plan", "Ahead by the bending"], (index) => {
      leads = index === 1;
      renew();
    }),
    picture,
    make(
      "small",
      {},
      "A motion that fits the arm pushes it in three steps, half a swing apart. The swings that they start cancel out, and no computer is needed for that. Whoever knows the load and the pose can also reckon how far the arm will bend, and let the shoulder go ahead by that much. Both together are better than each alone.",
    ),
    make(
      "div.mixer.named",
      {},
      slider("Corrections on the way", { least: 0, most: 100, step: 1, value: steering.corrections }, (value) => String((steering = { ...steering, corrections: value }).corrections), () => renew()),
      slider("The arm would swing on its way", { least: 1.2, most: 6, step: 0.1, value: swings }, (value) => `${(swings = value)} times`, () => renew()),
      slider("Its load is heavier than planned by", { least: 0, most: 0.5, step: 0.01, value: off }, (value) => percent((off = value)), () => renew()),
      slider("Each gate that switches takes", { least: -20, most: -14, step: 0.1, value: Math.log10(steering.gate) }, (value) => quantity((steering = { ...steering, gate: 10 ** value }).gate, "J"), () => renew()),
    ),
    chart,
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "At its goal, the hand swings on by"), swing),
      make("div", {}, make("dt", {}, "Gates that switch for one movement"), gates),
      make("div", {}, make("dt", {}, "Steering takes"), energy),
      make("div", {}, make("dt", {}, "Little enough for the smallest arms?"), verdict),
    ),
  );
  renew();
  return box;
}

/** The arm from the side, on a shoulder in the middle. Places from 0 to 1 are on an arc from the left to the right. */
function arm({ pen, width, height, colour }: Paper, place: number, meant: number, share: number): void {
  const [x, y] = [0.5 * width, 0.9 * height];
  const long = Math.min(0.7 * height, 0.4 * width);
  const point = (place: number): [number, number] => {
    const angle = Math.PI * (0.94 - 0.88 * place);
    return [x + long * Math.cos(angle), y - long * Math.sin(angle)];
  };
  pen.lineCap = "round";
  // Where the part comes from, and where it belongs.
  pen.fillStyle = colour("line");
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  for (const end of [0, 1]) {
    const [a, b] = point(end);
    pen.fillRect(a - 0.09 * width, b + 13, 0.18 * width, 0.1 * height);
    pen.strokeRect(a - 0.09 * width, b + 13, 0.18 * width, 0.1 * height);
  }
  const [hand, goal] = [point(place), point(meant)];
  // Where it swings, the arm bends between its shoulder and its hand.
  const middle: [number, number] = [x + 0.5 * (goal[0] - x), y + 0.5 * (goal[1] - y)];
  for (const [line, name] of [[13, "outline"], [10, "mustard"]] as const) {
    pen.strokeStyle = colour(name);
    pen.lineWidth = line;
    pen.beginPath();
    pen.moveTo(x, y);
    pen.quadraticCurveTo(...middle, ...hand);
    pen.stroke();
  }
  pen.fillStyle = colour("quiet");
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  pen.beginPath();
  pen.arc(x, y, 13, 0, 2 * Math.PI);
  pen.fill();
  pen.stroke();
  pen.fillStyle = colour("teal");
  pen.fillRect(hand[0] - 12, hand[1] - 12, 24, 24);
  pen.strokeRect(hand[0] - 12, hand[1] - 12, 24, 24);
  pen.strokeStyle = colour("coral");
  pen.lineWidth = 2.5;
  pen.beginPath();
  pen.arc(...goal, 20, 0, 2 * Math.PI);
  pen.stroke();
  pen.lineCap = "butt";
  if (share < 1) return;
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillStyle = colour("ink");
  pen.textAlign = "center";
  pen.fillText("It should be at rest now", x, 16);
}

function record({ pen, width, height, colour }: Paper, way: number[], plan: (share: number) => number, now: number): void {
  const [left, right, top, bottom] = [40, width - 8, 0.2 * height, height - 24];
  const across = (share: number) => left + (share / 1.5) * (right - left);
  const up = (place: number) => bottom - Math.max(-0.05, Math.min(1.35, place)) * (bottom - top);
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  for (const [place, name] of [[0, "Left"], [1, "Right"]] as const) {
    pen.strokeStyle = colour("line");
    pen.lineWidth = 1;
    pen.beginPath();
    pen.moveTo(left, up(place));
    pen.lineTo(right, up(place));
    pen.stroke();
    pen.fillStyle = colour("quiet");
    pen.textAlign = "right";
    pen.fillText(name, left - 6, up(place));
  }
  const line = (name: "quiet" | "coral", wide: number, place: (share: number) => number) => {
    pen.strokeStyle = colour(name);
    pen.lineWidth = wide;
    pen.beginPath();
    for (let share = 0; share <= 1.5; share += 0.005) pen.lineTo(across(share), up(place(share)));
    pen.stroke();
  };
  line("quiet", 4, plan);
  line("coral", 2, (share) => between(way, (share / 1.5) * (way.length - 1)));
  const place = between(way, (now / 1.5) * (way.length - 1));
  pen.beginPath();
  pen.arc(across(now), up(place), 5, 0, 2 * Math.PI);
  pen.fillStyle = colour("coral");
  pen.fill();
  pen.fillStyle = colour("ink");
  pen.textAlign = "center";
  pen.fillText("Coral: the hand. Grey: where it is meant to be", 0.5 * (left + right), bottom + 14);
}
