// How a tool puts a pair of carbon atoms on diamond, between two pairs that lie there already, and is pulled off again. The atoms and
// energies come from crates/apm-md/data/landing.xyz.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, moving, slider } from "./bench";
import { barrier, enough, lowest, takes, type Way } from "./crossing";
import { balls, between, type Course, Energies, seen } from "./drawing";

/** The landing, as `bench_landing.py` writes it. */
export interface Landing extends Course {
  /** Which atoms are laid. Those before them are the diamond, and those after them the tool. */
  pair: [number, number];
  /** How far the tool has moved in each picture, Å, down and then up again, and the energy there, eV. */
  moved: number[];
  energy: number[];
}

/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 15;
const MIDDLE = 5;
/** What there is to say from which picture on. Four bonds tie the pair to the diamond in the end. */
const SAYS: [from: number, text: string][] = [
  [0, "The tool brings a pair of carbon atoms, drawn in red, down between two pairs that lie there already. The first of four bonds to the diamond is there."],
  [4, "The second bond is there. Now one of the two atoms sits where it belongs."],
  [7, "The other one has bonded to its neighbour."],
  [12, "All four bonds are there, and the tool still holds the pair."],
  [14, "The tool is pulled off. The germanium lets go, and the pair stays where it is."],
];

export function landing({ exhaust: { missed }, paints, stays }: Facts, way: Landing): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const down: Way = way.moved.slice(0, lowest(way.energy) + 1).map((moved, index) => [moved, way.energy[index]!]);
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
    const energies = new Energies(paper, [0, down.at(-1)![0]], [-6, 1], [-6, -4, -2, 0], [0.2, 0.6, 1], "How far the tool has come down");
    energies.line(down, "coral");
    energies.here([between(way.moved, step()), between(way.energy, step())]);
  });

  const says = make("small", {}, "");
  const [long, time] = [make("dd", {}), make("dd", {})];
  const renew = () => {
    write(says, SAYS.findLast(([from]) => from <= step())![1]);
    write(long, moment(takes(climb, kelvin)));
    write(time, `${enough(climb, kelvin, { seconds: stays, missed }) ? "Yes" : "No"}: the tool stays for ${moment(stays)}, and hardly any pair may fail`);
  };
  const box = bench(
    "Computed",
    "How the first bond forms is not shown: the end of the pair swings over from the tool, and climbs 0.2 to 0.3 eV. The atoms were not shaken by heat here, and only a small piece of the diamond and the tool was calculated. Such energies are often off by 0.1 or 0.2 electronvolts. Nobody has done it with a real tool on diamond yet.",
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Move the tool", { least: 0, most: 100, step: 1, value: 100 * share }, (value) => {
        share = value / 100;
        const [moved, turn] = [between(way.moved, step()), down.at(-1)![0]];
        return moved > turn ? `${rounded(moved - turn)} Å up again` : `${rounded(moved)} Å down`;
      }, () => renew()),
    ),
    chart,
    make(
      "div.mixer.named",
      {},
      slider("Temperature", { least: 100, most: 500, step: 5, value: kelvin }, (value) => `${(kelvin = value)} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "What the pair has to climb on the way down"), make("dd", {}, `${rounded(climb)} eV`)),
      make("div", {}, make("dt", {}, "On average, that takes"), long),
      make("div", {}, make("dt", {}, "Is that fast enough?"), time),
      make("div", {}, make("dt", {}, "What it takes to pull the tool off"), make("dd", {}, `${rounded(way.energy.at(-1)! - down.at(-1)![1])} eV`)),
    ),
  );
  renew();
  return box;
}
