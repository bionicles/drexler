// How often a reaction takes the wrong way: something shakes in a valley between two passes, until it gets over one of them.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, rounded } from "../format";
import { bench, moving, plot, slider, type Paper } from "./bench";
import { between } from "./drawing";
import { crosses, errs, land, margin, type Valley } from "./passing";

/** So many are on show at once, and one of them gets over the lower pass so many times a second. */
const CROWD = 60;
const GOES = 0.5;
/** Seconds for the way over a pass and down. */
const RUNS = 0.7;

interface Traveller {
  /** Which way it goes, and since when, or that it is still in the valley. */
  way: -1 | 0 | 1;
  since: number;
}

export function mistakes({ exhaust: { missed }, warm }: Facts): HTMLElement {
  let valley: Valley = { right: 0.35, wrong: 0.6, kelvin: warm[1] };
  const crowd: Traveller[] = Array.from({ length: CROWD }, () => ({ way: 0, since: 0 }));
  let [right, wrong, before] = [0, 0, 0];

  const picture = moving("Things that shake in a valley. Most leave over the lower pass, and some over the higher one", 0.62, (paper, seconds) => {
    const passed = seconds - before;
    before = seconds;
    // Slowed so that the lower pass is crossed as often as one can watch.
    const often = crosses(valley);
    const slow = GOES / Math.max(often.right, often.wrong);
    const leaves = -Math.expm1(-(often.right + often.wrong) * slow * passed);
    const wrongShare = errs(valley);
    for (const one of crowd) {
      if (one.way && seconds - one.since > RUNS + 0.4) one.way = 0;
      if (one.way) continue;
      const luck = Math.random();
      if (luck >= leaves) continue;
      one.way = luck < leaves * wrongShare ? 1 : -1;
      one.since = seconds;
      if (one.way < 0) right++;
      else wrong++;
    }
    scene(paper, valley, crowd, seconds);
    write(tally, seconds ? `Correct reactions so far · ${count(right, 9)}. Errors · ${count(wrong, 9)}.` : "");
  });
  const tally = make("small", {}, "");
  const [share, quick, needs, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    [right, wrong] = [0, 0];
    const wrongs = errs(valley);
    write(share, wrongs > 0.01 ? `${rounded(100 * wrongs)} in 100` : `one in ${count(1 / wrongs)}`);
    write(quick, moment(1 / crosses(valley).right));
    write(needs, `${rounded(margin(valley.kelvin, missed))} eV`);
    write(enough, `${wrongs <= missed ? "Yes" : "No"}. Limit of one error in ${count(1 / missed)}`);
  };
  const box = bench(
    "Rehearsed",
    "We assume equal attempt rates and ignore tunnelling. The experiment would measure the unwanted barriers for each step.",
    plot(picture, "Energy above start (eV)", "Reaction progress", "Both routes start in the middle at 0 eV. Each dot crosses one barrier, to the left or right."),
    tally,
    make(
      "div.mixer.named",
      {},
      slider("Energy barrier for the correct reaction", { least: 0.05, most: 0.8, step: 0.01, value: valley.right }, (value) => `${rounded((valley = { ...valley, right: value }).right)} eV`, () => renew()),
      slider("Energy barrier for the wrong reaction", { least: 0.05, most: 1.4, step: 0.01, value: valley.wrong }, (value) => `${rounded((valley = { ...valley, wrong: value }).wrong)} eV`, () => renew()),
      slider("Temperature", { least: 100, most: 1500, step: 0.05, value: valley.kelvin }, (value) => `${(valley = { ...valley, kelvin: value }).kelvin} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Chance of the wrong reaction"), share),
      make("div", {}, make("dt", {}, "Mean wait for the correct reaction alone"), quick),
      make("div", {}, make("dt", {}, "Extra barrier needed on the wrong route"), needs),
      make("div", {}, make("dt", {}, "Does the error rate pass?"), enough),
    ),
  );
  renew();
  return box;
}

/** The land from the side, and everyone in it. */
function scene({ pen, width, height, colour }: Paper, valley: Valley, crowd: Traveller[], seconds: number): void {
  const across = (at: number) => ((at + 1.6) / 3.2) * width;
  const highest = Math.max(valley.right, valley.wrong, 0.5);
  const up = (energy: number) => 0.92 * height - ((energy + 0.35) / (highest + 0.35)) * 0.69 * height;
  const line = () => {
    for (let n = 0; n <= 120; n++) pen.lineTo(across(-1.6 + (3.2 * n) / 120), up(land(valley, -1.6 + (3.2 * n) / 120)));
  };
  pen.beginPath();
  pen.moveTo(0, height);
  line();
  pen.lineTo(width, height);
  pen.closePath();
  pen.fillStyle = colour("line");
  pen.fill();
  pen.beginPath();
  line();
  pen.strokeStyle = colour("ink");
  pen.lineWidth = 2;
  pen.stroke();
  crowd.forEach(({ way, since }, n) => {
    // In the valley, each shakes at its own pace, and further when it is warm.
    const reach = 0.16 + 0.12 * Math.sqrt(valley.kelvin / 1500);
    const shakes = reach * Math.sin((3 + (n % 7)) * seconds + n) * Math.cos(1.7 * n);
    const at = way ? between([shakes, way * 0.8, way * (1.3 + 0.25 * ((n * 0.618) % 1))], 2 * Math.min(1, (seconds - since) / RUNS)) : shakes;
    pen.beginPath();
    pen.arc(across(at), up(land(valley, at)) - 5, 4.5, 0, 2 * Math.PI);
    pen.fillStyle = colour(way > 0 ? "coral" : "teal");
    pen.fill();
  });
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillStyle = colour("ink");
  pen.textBaseline = "bottom";
  pen.textAlign = "center";
  pen.fillText(`Correct · ${valley.right} eV`, across(-0.8), up(valley.right) - 14);
  pen.fillText(`Wrong · ${valley.wrong} eV`, across(0.8), up(valley.wrong) - 14);
  pen.fillText("←  Start · 0 eV  →", across(0), up(0) + 20);
}
