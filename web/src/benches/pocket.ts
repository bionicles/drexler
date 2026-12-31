// Pockets for acetylene in a gas: molecules come and go, and what counts is how many pockets are empty.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { arrives, empty, leaves, type Gas } from "./filling";

/** Pockets side by side in the picture, and how often one of them gets a molecule there, 1/s. */
const [ACROSS, DOWN] = [10, 6];
const COMES = 1.2;
/** How long a pocket of the mill has to fill, s. */
const PASSES = 1e-7;

export function pocket({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "empty-pockets")!.limit as { AtMost: number };
  let gas: Gas = { pressure: 1e5, kelvin: 300, grip: 0.36 };
  const full = Array.from({ length: ACROSS * DOWN }, () => true);
  let before = 0;

  const picture = moving("Pockets in a crystal. Molecules of acetylene fly in, and some get out again", (DOWN + 0.6) / ACROSS, (paper, seconds) => {
    const passed = (seconds - before) * (COMES / arrives(gas));
    before = seconds;
    const [comes, goes] = [arrives(gas), leaves(gas)].map((often) => 1 - Math.exp(-often * passed)) as [number, number];
    full.forEach((held, n) => (full[n] = held ? Math.random() >= goes : Math.random() < comes));
    crystal(paper, full);
  });
  const slowed = make("small", {}, "");
  const [bare, stays, moves, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const share = (value: number) => (value < 1e-9 ? "practically none" : `one in ${count(1 / value)}`);
  const renew = () => {
    write(slowed, `Slowed ${count(arrives(gas) / COMES)} times.`);
    write(bare, share(empty(gas)));
    write(stays, moment(1 / leaves(gas)));
    const passing = empty(gas, PASSES);
    write(moves, share(passing));
    write(enough, `${passing <= limit.AtMost ? "Yes" : "No"}: at most one in ${count(1 / limit.AtMost)} may be empty`);
  };
  const box = bench(
    "Rehearsed",
    "How firmly the best crystal really holds acetylene in every one of its pockets is what the experiment would find out. Here you choose it. These sums let every molecule in that hits the mouth of an empty pocket.",
    picture,
    slowed,
    make(
      "div.mixer.named",
      {},
      slider("A pocket holds a molecule with", { least: 0.2, most: 0.8, step: 0.01, value: gas.grip }, (value) => `${rounded((gas = { ...gas, grip: value }).grip)} eV`, () => renew()),
      slider("Pressure of the gas", { least: 2, most: 6.5, step: 0.05, value: Math.log10(gas.pressure) }, (value) => quantity((gas = { ...gas, pressure: 10 ** value }).pressure, "Pa"), () => renew()),
      slider("Temperature", { least: 200, most: 450, step: 5, value: gas.kelvin }, (value) => `${(gas = { ...gas, kelvin: value }).kelvin} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Empty pockets, if the crystal rests"), bare),
      make("div", {}, make("dt", {}, "A molecule stays in its pocket for"), stays),
      make("div", {}, make("dt", {}, `Empty pockets in a mill, which have ${moment(PASSES)} to fill`), moves),
      make("div", {}, make("dt", {}, "Would that do?"), enough),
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
