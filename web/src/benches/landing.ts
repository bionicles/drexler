// How a tool puts a pair of carbon atoms on diamond, between two pairs that lie there already, and is pulled off again. The atoms and
// energies come from crates/apm-md/data/laying.xyz and landing.xyz.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, moving, plot, slider } from "./bench";
import { barrier, enough, takes, type Way } from "./crossing";
import { balls, between, colours, type Course, Energies, seen } from "./drawing";

/** The landing, as `bench_landing.py` writes it. */
export interface Landing extends Course {
  /** Which atoms are laid. Those before them are the diamond, and those after them the tool. */
  pair: [number, number];
  /** How many pictures there are until the pair lies in its place. In the others, the tool is pulled off. */
  down: number;
  /** For each picture, the bonds that tie the pair to the diamond, and the energy, eV. */
  bonds: number[];
  energy: number[];
}

/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 15;
const MIDDLE = 5;
/** What there is to say, by the number of bonds between the pair and the diamond, and in the end. */
const SAYS = [
  "The tool lowers the red carbon pair between two pairs on the diamond. One carbon must leave the germanium and swing toward the surface.",
  "The first of four bonds to the diamond is there, and the tool goes on down.",
  "The second bond is there. Now one of the two atoms sits where it belongs.",
  "The other one has bonded to its neighbour.",
  "All four bonds are there, and the tool still holds the pair.",
];
const PULLED = "The tool is pulled off. The germanium lets go, and the pair stays where it is.";

export function landing({ exhaust: { missed }, paints, stays }: Facts, way: Landing): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const down: Way = way.energy.slice(0, way.down).map((energy, index) => [index, energy]);
  const climb = barrier(down);
  let share = 0;
  let kelvin = 350;

  const step = () => share * (way.places.length - 1);
  const [first, last] = way.pair;
  const fill = (coral: string) => (index: number, name: string) =>
    index >= first && index <= last ? coral : paint(name === "Ge" ? "Germanium" : name === "H" ? "Hydrogen" : index > last ? "Tool" : "Carbon");
  const picture = moving("A tool presses a pair of carbon atoms on to diamond, and is pulled off", 0.8, (paper, seconds) =>
    balls(paper, seen(way, step(), seconds, fill(paper.colour("coral"))), TALL, MIDDLE),
  );
  const chart = moving("Energy while the tool comes down", 0.6, (paper) => {
    const energies = new Energies(paper, [0, down.length - 1], [-8.4, 1], [-8, -6, -4, -2, 0], []);
    energies.line(down, "coral");
    if (step() <= down.length - 1) energies.here([step(), between(way.energy, step())]);
  });

  const says = make("small", {}, "");
  const [long, time] = [make("dd", {}), make("dd", {})];
  const renew = () => {
    write(says, step() > way.down - 1 ? PULLED : SAYS[way.bonds[Math.floor(step())]!]!);
    write(long, moment(takes(climb, kelvin)));
    write(time, `${enough(climb, kelvin, { seconds: stays, missed }) ? "Yes" : "No"}: the tool stays for ${moment(stays)}, and hardly any pair may fail`);
  };
  const box = bench(
    "Computed",
    "The atoms were not shaken by heat here, and only a small piece of the diamond and the tool was calculated. Such energies are often off by 0.1 or 0.2 electronvolts. Nobody has done it with a real tool on diamond yet.",
    picture,
    says,
    colours("Teal is the tool, and grey is the diamond."),
    make(
      "div.mixer.named",
      {},
      slider("Reaction progress including withdrawal", { least: 0, most: 100, step: 1, value: 100 * share }, (value) => {
        share = value / 100;
        return `${value}%`;
      }, () => renew()),
    ),
    plot(chart, "Energy from start (eV)", "Progress down to diamond", "The dot follows the descent. Withdrawal is outside this graph."),
    make(
      "div.mixer.named",
      {},
      slider("Temperature", { least: 100, most: 500, step: 5, value: kelvin }, (value) => `${(kelvin = value)} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Energy barrier during descent"), make("dd", {}, `${rounded(climb)} eV`)),
      make("div", {}, make("dt", {}, "Mean time to cross"), long),
      make("div", {}, make("dt", {}, "Is that fast enough?"), time),
      make("div", {}, make("dt", {}, "Energy to remove the tool"), make("dd", {}, `${rounded(way.energy.at(-1)! - down.at(-1)![1])} eV`)),
    ),
  );
  renew();
  return box;
}
