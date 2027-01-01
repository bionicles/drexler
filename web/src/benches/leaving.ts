// How the hydrogen leaves the factory: a used taker puts it on a crystal of germanium, the next one puts another beside it, and
// where the crystal is hot, both leave. The atoms and energies come from crates/apm-md/data/onto_germanium.xyz.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, percent, rounded } from "../format";
import { bench, choice, moving, plot, slider } from "./bench";
import { highest } from "./valleys";
import { barrier, type Way } from "./crossing";
import { balls, between, type Course, Energies, seen } from "./drawing";

/** One hydrogen on its way, as `bench_germanium.py` writes it: from far away until the crystal has it. */
export interface Hop extends Course {
  /** Which atom goes over, and how many before it belong to the crystal. */
  goes: number;
  crystal: number;
  /** How far it still is from its place in each picture, Å, and the energy there, eV. */
  apart: number[];
  energy: number[];
}

/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 14;
const MIDDLE = 1.6;
/** What is drawn of the way, Å: before that, nothing happens. */
const NEAR = 3;

declare module "../engine" {
  interface Facts {
    pressure: number;
    vacancy: number;
    sheet: [occupied: number, seconds: number | null][];
    seals: [gap: number, eV: number][];
    motor_mass: number;
  }
}

export function leaving({ exhaust, stays, warm, paints, pressure, vacancy, sheet }: Facts, hops: Hop[]): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const limit = highest(stays, warm[0], vacancy);
  let hop = hops[0]!;
  let share = 0.25;
  let celsius = 550;

  const step = () => share * (hop.places.length - 1);
  const picture = moving("A hydrogen carrier comes down on a pair of germanium atoms, and its hydrogen goes over", 0.8, (paper, seconds) => {
    const { goes, crystal } = hop;
    const fill = (index: number, name: string) =>
      index === goes ? paper.colour("coral") : paint(name === "Ge" ? "Germanium" : name === "H" ? "Hydrogen" : index < crystal ? "Tool" : "Carbon");
    balls(paper, seen(hop, step(), seconds, fill), TALL, MIDDLE);
  });
  const chart = moving("Energy while the hydrogen goes over to the crystal", 0.6, (paper) => {
    const energies = new Energies(paper, [NEAR, hop.apart.at(-1)!], [-1, 0.6], [-1, -0.5, 0], [3, 2.5, 2]);
    energies.line(hop.apart.map((apart, index): Way[number] => [apart, hop.energy[index]!]), "coral");
    energies.here([between(hop.apart, step()), between(hop.energy, step())]);
  });

  const says = make("small", {}, "");
  const [climb, gain, leave] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const now = between(hop.apart, step());
    const action = now > NEAR ? SAYS.comes : now > 1.8 ? SAYS.goes : hop === hops[0] ? SAYS.first : SAYS.second;
    write(says, `Red marks the hydrogen being transferred. ${action}`);
    const way = hop.apart.map((apart, index): Way[number] => [apart, hop.energy[index]!]);
    write(climb, `${rounded(barrier(way))} eV`);
    write(gain, `${rounded(-hop.energy.at(-1)!)} eV`);
    const [held, seconds] = sheet[(celsius - 300) / 10]!;
    write(leave, `${seconds === null ? "Out of reach" : moment(seconds)}. At equilibrium ${percent(held)} of sites hold hydrogen.`);
  };
  const box = bench(
    "Computed",
    "The atoms were not shaken by heat here, and only a small piece of the crystal was calculated. How the pairs leave has been measured, at 230 to 280 degrees. The estimate assumes rapid hopping, single atoms as well as pairs, and 1 eV binding per molecule. Sheet lifetime is unknown.",
    choice("Hydrogen transfer", ["First hydrogen", "Second hydrogen"], (index) => {
      hop = hops[index]!;
      renew();
    }),
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Lower the hydrogen carrier", { least: 0, most: 100, step: 1, value: 100 * share }, (value) => {
        share = value / 100;
        return `${value}%`;
      }, () => renew()),
    ),
    plot(chart, "Energy from start (eV)", "Distance to site (Å)", `The dot follows the hydrogen near the crystal. With ${exhaust.visits} independent visits at the daily speed, the cold mill allows at most ${rounded(limit, 3)} eV.`),
    make(
      "div.mixer.named",
      {},
      slider("Crystal temperature during release", { least: 300, most: 750, step: 10, value: celsius }, (value) => `${(celsius = value)} °C`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, `Transfer barrier (limit ${rounded(limit, 3)} eV)`), climb),
      make("div", {}, make("dt", {}, "Energy released on transfer"), gain),
      make("div", {}, make("dt", {}, `Time to ${percent(vacancy)} occupied sites at ${pressure} Pa, with ${exhaust.visits} chances to transfer`), leave),
    ),
  );
  renew();
  return box;
}

const SAYS = {
  comes: "A tool lowers a hydrogen atom. A germanium atom on the side weakens the tool’s grip.",
  goes: "The hydrogen lies between the carrier’s carbon atom and an atom of the crystal.",
  first: "The first hydrogen has bonded to the crystal. The next site is empty.",
  second: "Now there are two side by side. When the crystal gets hot, they leave together, as gas.",
};
