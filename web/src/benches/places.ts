// A hundred places on a surface that were chosen beforehand, one try at each, and what the hits prove.

import { calm } from "../calm";
import { make, write } from "../dom";
import { percent } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { between95, passes } from "./trials";

/** What is tried: how many of a hundred have to work, and what one sees. */
export interface Test {
  needed: number;
  label: string;
  /** How it looks: pairs of atoms side by side in rows, or single ones. */
  pairs: boolean;
  hit: string;
  miss: string;
  open: string;
}

export const CARBON_ON_SILICON: Test = {
  needed: 80,
  label: "A surface of silicon from above. At each chosen place, a tool tries to put down a pair of carbon atoms",
  pairs: true,
  hit: "Circles mean the pair sits where it should.",
  miss: "Squares mean the pair missed or failed to stick.",
  open: "We need an independent replication to measure the success rate.",
};
export const HYDROGEN_OFF_DIAMOND: Test = {
  needed: 90,
  label: "A surface of diamond from above, with a hydrogen on every atom. At each chosen place, a tool tries to take off just one",
  pairs: false,
  hit: "Circles mean just one hydrogen is gone.",
  miss: "Squares mean none or more than one.",
  open: "The success rate on diamond is unknown.",
};

const TRIES = 100;
/** Tries a second, and how long the result is shown, s. */
const PACE = 9;
const RESTS = 3;
/** Rows and columns of chosen places, and atoms from one place to the next. */
const SIDE = 10;
const APART = 4;

export function places({ needed, label, pairs, hit, miss, open }: Test): HTMLElement {
  let chance = 0.85;
  let results: boolean[] = [];
  let begun: number | undefined;

  const picture = moving(label, 1, (paper, seconds) => {
    if (begun === undefined || seconds - begun > TRIES / PACE + RESTS) [results, begun] = [[], seconds];
    const done = calm.matches ? TRIES : Math.min(TRIES, Math.floor((seconds - begun) * PACE));
    if (results.length < done) {
      while (results.length < done) results.push(Math.random() < chance);
      tell();
    }
    surface(paper, results, pairs);
  });
  const says = make("small", {}, `${hit} ${miss} The large ring marks the next site. Small rings are untested.`);
  const [hits, lies, verdict, likely] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const tell = () => {
    const good = results.filter(Boolean).length;
    write(hits, `${good} of ${results.length}`);
    write(lies, results.length ? between95(good, results.length).map(percent).join(" to ") : "0 to 100%");
    // It may be decided before the end.
    const left = TRIES - results.length;
    write(verdict, good >= needed ? "Passed" : good + left < needed ? "Failed" : "Not decided yet");
  };
  const renew = () => {
    [results, begun] = [[], undefined];
    tell();
    const sure = passes(chance, TRIES, needed);
    write(likely, sure > 0.995 ? "nearly always" : sure < 0.005 ? "hardly ever" : percent(sure));
  };
  const box = bench(
    "Rehearsed",
    `${open} Independent observers score all sites chosen in advance.`,
    picture,
    says,
    make("div.mixer.named", {}, slider("Assumed success rate per attempt", { least: 0.3, most: 1, step: 0.01, value: chance }, (value) => percent((chance = value)), () => renew())),
    make(
      "dl.figures",
      {},
      make("div", {}, make("dt", {}, "Observed hits so far"), hits),
      make("div", {}, make("dt", {}, "Success rate (95% confidence interval)"), lies),
      make("div", {}, make("dt", {}, `At least ${needed} of ${TRIES} have to work`), verdict),
      make("div", {}, make("dt", {}, `Chance of passing ${TRIES} trials`), likely),
    ),
  );
  renew();
  return box;
}

/** Rows of atoms, and the chosen places among them, with a ring around the one where the tool is. */
function surface({ pen, width, height, colour }: Paper, results: boolean[], pairs: boolean): void {
  pen.fillStyle = colour("line");
  pen.fillRect(0, 0, width, height);
  const cell = width / (SIDE * APART);
  pen.fillStyle = colour("quiet");
  pen.globalAlpha = 0.14;
  for (let row = 0; row < SIDE * APART; row++) {
    // Pairs lie across their row, and every second row stays dark.
    if (pairs && row % 2) continue;
    for (let column = 0; column < SIDE * APART; column++) {
      for (const aside of pairs ? [-0.28, 0.28] : [0]) {
        pen.beginPath();
        pen.arc((column + 0.5) * cell, (row + 0.5 + aside + (!pairs && column % 2 ? 0.3 : 0)) * cell, 0.24 * cell, 0, 2 * Math.PI);
        pen.fill();
      }
    }
  }
  pen.globalAlpha = 1;
  const at = (n: number): [number, number] => [((n % SIDE) + 0.5) * APART * cell, (Math.floor(n / SIDE) + 0.5) * APART * cell];
  results.forEach((good, n) => {
    const [x, y] = at(n);
    pen.beginPath();
    if (good) pen.arc(x, y, 0.75 * cell, 0, 2 * Math.PI);
    else pen.rect(x - 0.6 * cell, y - 0.6 * cell, 1.2 * cell, 1.2 * cell);
    pen.fillStyle = colour(good ? "teal" : "coral");
    pen.fill();
    pen.strokeStyle = colour("outline");
    pen.lineWidth = 1;
    pen.stroke();
  });
  // The places were chosen before the first try.
  pen.strokeStyle = colour("ink");
  for (let n = results.length; n < TRIES; n++) {
    const [x, y] = at(n);
    pen.globalAlpha = n === results.length ? 1 : 0.7;
    pen.lineWidth = n === results.length ? 2.5 : 1;
    pen.beginPath();
    pen.arc(x, y, (n === results.length ? 1.5 : 0.8) * cell, 0, 2 * Math.PI);
    pen.stroke();
  }
  pen.globalAlpha = 1;
}
