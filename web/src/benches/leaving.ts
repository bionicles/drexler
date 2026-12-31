// How the hydrogen leaves the factory: a used taker puts it on a crystal of germanium, the next one puts another beside it, and
// where the crystal is hot, both leave. The atoms and energies come from crates/apm-md/data/onto_germanium.xyz.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { barrier, empties, type Way } from "./crossing";
import { balls, between, Energies, SIZE, type Element } from "./drawing";

/** One hydrogen on its way, as `bench_germanium.py` writes it: from far away until the crystal has it. */
export interface Hop {
  atoms: Element[];
  /** Which atom goes over, and how many before it belong to the crystal. */
  goes: number;
  crystal: number;
  /** How far it still is from its place in each picture, Å, and the energy there, eV. */
  apart: number[];
  energy: number[];
  /** Where all atoms are in each picture, Å. The crystal is below, and the middle of the pair is at the origin. */
  places: number[][];
}

/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 14;
const MIDDLE = 1.6;
/** What is drawn of the way, Å: before that, nothing happens. */
const NEAR = 3;

export function leaving({ exhaust, paints }: Facts, hops: Hop[]): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  let hop = hops[0]!;
  let share = 0.25;
  let celsius = 650;

  const step = () => share * (hop.places.length - 1);
  const picture = moving("A used taker comes down on a pair of germanium atoms, and its hydrogen goes over", 0.8, (paper, seconds) => atoms(paper, hop, step(), seconds, paint));
  const chart = moving("Energy while the hydrogen goes over to the crystal", 0.6, (paper) => {
    const energies = new Energies(paper, [NEAR, hop.apart.at(-1)!], [-1, 0.6], [-1, -0.5, 0], [3, 2.5, 2], "Distance from the hydrogen to its place");
    energies.level(exhaust.climbs, "ink", [5, 4]);
    energies.label("More would be too slow", [2.4, exhaust.climbs], "ink", -9);
    energies.line(hop.apart.map((apart, index): Way[number] => [apart, hop.energy[index]!]), "coral");
    energies.here([between(hop.apart, step()), between(hop.energy, step())]);
  });

  const says = make("small", {}, "");
  const [climb, gain, leave] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const now = between(hop.apart, step());
    write(says, now > NEAR ? SAYS.comes : now > 1.8 ? SAYS.goes : hop === hops[0] ? SAYS.first : SAYS.second);
    const way = hop.apart.map((apart, index): Way[number] => [apart, hop.energy[index]!]);
    write(climb, `${rounded(barrier(way))} eV`);
    write(gain, `${rounded(-hop.energy.at(-1)!)} eV`);
    write(leave, moment(empties(exhaust, celsius + 273.15)));
  };
  const box = bench(
    "Computed",
    "The atoms were not shaken by heat here, and only a small piece of the crystal was calculated. How the pairs leave has been measured, at 230 to 280 degrees. How many rounds a crystal lasts, nobody knows.",
    choice("Which hydrogen", ["The first of a pair", "The second"], (index) => {
      hop = hops[index]!;
      renew();
    }),
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Lower the taker", { least: 0, most: 100, step: 1, value: 100 * share }, (value) => {
        share = value / 100;
        return `${value} %`;
      }, () => renew()),
    ),
    chart,
    make(
      "div.mixer.named",
      {},
      slider("Then the crystal is heated to", { least: 300, most: 750, step: 10, value: celsius }, (value) => `${(celsius = value)} °C`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, `What the hydrogen has to climb. ${rounded(exhaust.climbs)} eV would do`), climb),
      make("div", {}, make("dt", {}, "How much lower it is then"), gain),
      make("div", {}, make("dt", {}, "Until all pairs but one in 30 million have left"), leave),
    ),
  );
  renew();
  return box;
}

const SAYS = {
  comes: "A used taker comes down. A germanium atom holds it from the side, and that has loosened its hydrogen, drawn in red.",
  goes: "The hydrogen lies between the carbon of the taker and an atom of the crystal.",
  first: "The crystal has it. Beside it, the other atom of the pair waits for the next one.",
  second: "Now there are two side by side. When the crystal gets hot, they leave together, as gas.",
};

/** The crystal and the taker above it, from the side. */
function atoms(paper: Paper, { atoms: names, goes, crystal, places }: Hop, step: number, seconds: number, paint: (name: string) => string): void {
  const before = Math.min(Math.floor(step), places.length - 2);
  const pair = [places[before]!, places[before + 1]!] as const;
  const turn = 0.45 + 0.3 * Math.sin(0.4 * seconds);
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  const seen = names.map((name, i) => {
    const [x, y, z] = [0, 1, 2].map((axis) => between(pair.map((place) => place[3 * i + axis]!), step - before)) as [number, number, number];
    const fill = i === goes ? paper.colour("coral") : paint(name === "Ge" ? "Germanium" : name === "H" ? "Hydrogen" : i < crystal ? "Tool" : "Carbon");
    return { x: x * cos + y * sin, deep: y * cos - x * sin, z, size: SIZE[name], fill, clear: 1 };
  });
  balls(paper, seen, TALL, MIDDLE);
}
