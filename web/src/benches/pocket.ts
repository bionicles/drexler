// Pockets for acetylene in a gas: molecules come and go, and what counts is how many pockets are empty.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { arrives, empty, leaves, transport, type Gas } from "./filling";

/** Pockets side by side in the picture, and how often one of them gets a molecule there, 1/s. */
const [ACROSS, DOWN] = [10, 6];
const COMES = 1.2;
declare module "../engine" {
  interface Facts {
    pocket: [grip: number, pressure: number, seconds: number];
  }
}

export function pocket({ questions, warm, roller, pocket: [grip, pressure, passes] }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "empty-pockets")!.limit as { AtMost: number };
  let gas: Gas = { pressure, kelvin: warm[1], grip };
  const trip = roller.trip * roller.daily / roller.nominal;
  let uncovered = trip;
  const full = Array.from({ length: ACROSS * DOWN }, () => true);
  let before = 0;

  const picture = moving("Pockets in a crystal. Molecules of acetylene fly in, and some get out again", (DOWN + 0.6) / ACROSS, (paper, seconds) => {
    const passed = (seconds - before) * (COMES / arrives(gas));
    before = seconds;
    const changes = -Math.expm1(-(arrives(gas) + leaves(gas)) * passed);
    const goes = empty(gas) * changes;
    const comes = changes - goes;
    full.forEach((held, n) => (full[n] = held ? Math.random() >= goes : Math.random() < comes));
    crystal(paper, full);
  });
  const slowed = make("small", {}, "");
  const [bare, stays, moves, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const [arrived, allowed] = [make("dd", {}), make("dd", {})];
  const share = (value: number) => quantity(value, "", 3).trim();
  const duration = (seconds: number) => seconds === 0 ? "0 ns" : seconds < 1e-6 ? quantity(seconds * 1e9, "ns", 3) : quantity(seconds * 1e6, "µs", 3);
  const renew = () => {
    write(slowed, `Watch acetylene enter and leave the pockets, slowed ${count(arrives(gas) / COMES)} times.`);
    write(bare, share(empty(gas)));
    write(stays, moment(1 / leaves(gas)));
    const { initial, atTool, allowed: budget } = transport(gas, passes, uncovered, limit.AtMost);
    write(moves, share(initial));
    write(arrived, share(atTool));
    write(allowed, budget < 0 ? "Already too empty" : duration(Math.min(budget, trip)));
    write(enough, `${atTool <= limit.AtMost ? "Yes" : "No"}. At most one in ${count(1 / limit.AtMost)} may be empty`);
  };
  const box = bench(
    "Rehearsed",
    "We assume every hit sticks. A lid must keep the molecule in until the pocket opens. Its actual opening time is unknown.",
    picture,
    slowed,
    make(
      "div.mixer.named",
      {},
      slider("Assumed acetylene binding energy", { least: 0.2, most: 1.1, step: 0.01, value: gas.grip }, (value) => `${rounded((gas = { ...gas, grip: value }).grip, 3)} eV`, () => renew()),
      slider("Local pressure after pipe losses", { least: -2, most: 1.7, step: 0.05, value: 0 }, (value) => quantity((gas = { ...gas, pressure: pressure * 10 ** value }).pressure, "Pa"), () => renew()),
      slider("Temperature", { least: 200, most: 450, step: 0.05, value: gas.kelvin }, (value) => `${(gas = { ...gas, kelvin: value }).kelvin} K`, () => renew()),
    ),
    make("p", {}, `The roller takes ${duration(trip)} to reach the tool at nominal speed. Outside the gas nothing refills the pocket. Assume a perfect seal while covered.`),
    make("div.mixer.named", {},
      // A square scale gives fine control near zero but still reaches the whole trip.
      slider("Time uncovered on the trip", { least: 0, most: 1000, step: 1, value: 1000 },
        (v) => duration(uncovered = trip * (v / 1000) ** 2), renew)),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Fraction empty in steady gas"), bare),
      make("div", {}, make("dt", {}, "Mean time in a pocket"), stays),
      make("div", {}, make("dt", {}, `Empty after ${moment(passes)} in the gas`), moves),
      make("div", {}, make("dt", {}, "Longest safe exposure"), allowed),
      make("div", {}, make("dt", {}, "Fraction empty at tool"), arrived),
      make("div", {}, make("dt", {}, "Full enough at handoff?"), enough),
    ),
  );
  renew();
  return box;
}

/** Pockets in a row above others, and in the full ones a molecule: two carbons between two hydrogens. */
function crystal({ pen, width, height, colour }: Paper, full: boolean[]): void {
  const cell = width / ACROSS;
  const edge = 0.5 * (height - DOWN * cell);
  pen.fillStyle = colour("line");
  pen.fillRect(0, 0, width, height);
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1;
  full.forEach((held, n) => {
    const [x, y] = [(0.5 + (n % ACROSS)) * cell, edge + (0.5 + Math.floor(n / ACROSS)) * cell];
    pen.beginPath();
    pen.ellipse(x, y, 0.42 * cell, 0.27 * cell, 0, 0, 2 * Math.PI);
    pen.fillStyle = colour("paper");
    pen.fill();
    if (!held) return;
    for (const [at, size, name] of [[-0.24, 0.085, "paper"], [0.24, 0.085, "paper"], [-0.09, 0.14, "coral"], [0.09, 0.14, "coral"]] as const) {
      pen.beginPath();
      pen.arc(x + at * cell, y, size * cell, 0, 2 * Math.PI);
      pen.fillStyle = colour(name);
      pen.fill();
      pen.stroke();
    }
  });
}
