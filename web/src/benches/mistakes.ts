// How often a reaction takes the wrong way: something shakes in a valley between two passes, until it gets over one of them.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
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

export function mistakes({ exhaust: { missed } }: Facts): HTMLElement {
  let valley: Valley = { right: 0.35, wrong: 0.6, kelvin: 348 };
  const crowd: Traveller[] = Array.from({ length: CROWD }, () => ({ way: 0, since: 0 }));
  let [right, wrong, before] = [0, 0, 0];

  const picture = moving("Things that shake in a valley. Most leave over the lower pass, and some over the higher one", 0.62, (paper, seconds) => {
    const passed = seconds - before;
    before = seconds;
    // Slowed so that the lower pass is crossed as often as one can watch.
    const often = crosses(valley);
    const slow = GOES / Math.max(often.right, often.wrong);
    const [goes, strays] = [often.right, often.wrong].map((rate) => 1 - Math.exp(-rate * slow * passed)) as [number, number];
    for (const one of crowd) {
      if (one.way && seconds - one.since > RUNS + 0.4) one.way = 0;
      if (one.way) continue;
      const luck = Math.random();
      if (luck >= goes + strays) continue;
      one.way = luck < goes ? -1 : 1;
      one.since = seconds;
      if (one.way < 0) right++;
      else wrong++;
    }
    scene(paper, valley, crowd, seconds);
    write(tally, seconds ? `So far, ${count(right, 9)} went the right way, and ${count(wrong, 9)} the wrong way.` : "");
  });
  const tally = make("small", {}, "");
  const [share, quick, needs, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    [right, wrong] = [0, 0];
    const wrongs = errs(valley);
    write(share, wrongs > 0.01 ? `${rounded(100 * wrongs)} in 100` : `one in ${count(1 / wrongs)}`);
    write(quick, moment(1 / crosses(valley).right));
    write(needs, `${rounded(margin(valley.kelvin, missed))} eV`);
    write(enough, `${wrongs <= missed ? "Yes" : "No"}: at most one in ${count(1 / missed)} may go wrong`);
  };
  const box = bench(
    "Rehearsed",
    "How high the wrong passes are is what the experiment would find out, for every step of the round. Here you choose it. These sums take both passes as equally wide, and leave out that light atoms can tunnel.",
    picture,
    tally,
    make(
      "div.mixer.named",
      {},
      slider("The right way climbs", { least: 0.05, most: 0.8, step: 0.01, value: valley.right }, (value) => `${rounded((valley = { ...valley, right: value }).right)} eV`, () => renew()),
      slider("The wrong way climbs", { least: 0.05, most: 1.4, step: 0.01, value: valley.wrong }, (value) => `${rounded((valley = { ...valley, wrong: value }).wrong)} eV`, () => renew()),
      slider("Temperature", { least: 100, most: 1500, step: 10, value: valley.kelvin }, (value) => `${(valley = { ...valley, kelvin: value }).kelvin} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "The wrong way is taken by"), share),
      make("div", {}, make("dt", {}, "Until one goes the right way, it takes"), quick),
      make("div", {}, make("dt", {}, "So much higher has the wrong pass to be"), needs),
      make("div", {}, make("dt", {}, "Is that rare enough for a block?"), enough),
    ),
  );
  renew();
  return box;
}

/** The land from the side, and everyone in it. */
function scene({ pen, width, height, colour }: Paper, valley: Valley, crowd: Traveller[], seconds: number): void {
  const across = (at: number) => ((at + 1.6) / 3.2) * width;
  const highest = Math.max(valley.right, valley.wrong, 0.5);
  const up = (energy: number) => 0.92 * height - ((energy + 0.35) / (highest + 0.35)) * 0.78 * height;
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
  pen.fillText("Right", across(-0.8), up(valley.right) - 14);
  pen.fillText("Wrong", across(0.8), up(valley.wrong) - 14);
}
