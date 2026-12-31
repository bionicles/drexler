// How acetylene gets on to a tool. Its atoms come from crates/apm-md/scripts/recharge.py, and the energies from check_loading.py.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { barrier, pressed, takes, type Way } from "./crossing";
import { balls, between, Energies, SIZE, type Element } from "./drawing";

/** One part of the way, as the scripts write it. */
export interface Part {
  name: string;
  atoms: Element[];
  apart: number[];
  /** Energies that were checked with the better method: at which step, and eV. */
  checked: [step: number, energy: number][];
  /** Where all atoms are at each step, Å, seen from between the two germanium atoms. The tool is above them. */
  places: number[][];
}

/** Steps a second, and how long whatever comes or goes takes for that, s. */
const STEPS = 6;
const COMES = 0.9;
const RESTS = 1;
/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 14.4;
const MIDDLE = -0.9;

export function loading({ roller, paints }: Facts, parts: Part[]): HTMLElement {
  const comes = parts[0]!;
  const way: Way = comes.checked.map(([step, energy]) => [comes.apart[step]!, energy]);
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  let force = 0;
  let kelvin = 300;

  /** Which step of which part is on show, and how far away what comes or goes is, 0–1. */
  const lengths = parts.map((part, index) => (index ? 2 * COMES : RESTS) + (part.places.length - 1) / STEPS);
  const whole = lengths.reduce((sum, length) => sum + length, RESTS);
  const at = (seconds: number) => {
    let rest = seconds % whole;
    const part = Math.max(0, lengths.findIndex((length) => (rest -= length) < 0));
    const last = parts[part]!.places.length - 1;
    if (rest >= 0) return { part: parts.length - 1, step: parts.at(-1)!.places.length - 1, coming: 0, going: 1 };
    const passed = rest + lengths[part]! - (part ? COMES : 0);
    const step = Math.min(last, Math.max(0, passed * STEPS));
    return { part, step, coming: part ? Math.max(0, -passed / COMES) : 0, going: part ? Math.max(0, (passed - last / STEPS) / COMES) : 0 };
  };

  const picture = moving("Acetylene comes to the end of a tool, bonds to two atoms of germanium, and loses both hydrogens", 0.8, (paper, seconds) => {
    const now = at(seconds || 10.5 / STEPS);
    atoms(paper, parts, now, seconds, paint);
    write(says, SAYS[now.part]!);
  });
  const chart = moving("Energy of the acetylene on its way to the tool", 0.6, (paper, seconds) => {
    const now = at(seconds || 10.5 / STEPS);
    energies(paper, way, pressed(way, force), now.part ? undefined : now.step);
  });
  const says = make("small", {}, "");
  const [left, long, time] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const climb = barrier(pressed(way, force));
    const average = takes(climb, kelvin);
    write(left, `${rounded(climb)} eV`);
    write(long, moment(average));
    // All but one in so many have to be on when the roller lets go.
    const enough = average * Math.log(1 / roller.missed) <= roller.seconds;
    write(time, `${enough ? "Yes" : "No"}: the roller touches a tool for ${moment(roller.seconds)}, and hardly any may stay empty`);
  };
  const box = bench(
    "Computed",
    "Its energies are often off by 0.1 or 0.2 electronvolts, and a better way over the barrier may be lower. What takes the hydrogens off in a real machine is not decided.",
    picture,
    says,
    chart,
    make(
      "div.mixer.named",
      {},
      slider("The roller presses with", { least: 0, most: 1.5, step: 0.05, value: 0 }, (value) => {
        force = value;
        return `${rounded(value)} nN`;
      }, () => renew()),
      slider("Temperature", { least: 100, most: 500, step: 5, value: kelvin }, (value) => `${(kelvin = value)} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "What it has to climb"), left),
      make("div", {}, make("dt", {}, "That takes about"), long),
      make("div", {}, make("dt", {}, "Is that fast enough?"), time),
    ),
  );
  renew();
  return box;
}

const SAYS = [
  "Acetylene comes from below, and bonds to both atoms of germanium.",
  "Another molecule with an open bond takes the first hydrogen, and there is nothing to climb.",
  "The next one takes the second. Now the tool holds a pair of carbon atoms, and is ready.",
];

/** The end of the tool and what comes to it, from the side. */
function atoms(
  paper: Paper,
  parts: Part[],
  now: { part: number; step: number; coming: number; going: number },
  seconds: number,
  paint: (name: string) => string,
): void {
  const { atoms: names, places } = parts[now.part]!;
  const tool = parts[0]!.atoms.length - 4;
  const before = Math.min(Math.floor(now.step), places.length - 2);
  const pair = [places[before]!, places[before + 1]!] as const;
  const turn = 0.5 + 0.35 * Math.sin(0.4 * seconds);
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  // Acetylene has two hydrogens on the tool, then one. Whoever comes last takes the last of them along.
  const kept = parts[0]!.atoms.length - now.part;
  const seen = names.map((name, i) => {
    const [x, y, z] = [0, 1, 2].map((axis) => between(pair.map((place) => place[3 * i + axis]!), now.step - before)) as [number, number, number];
    const visits = now.part > 0 && (i > kept || (i === kept && now.going > 0));
    const away = visits ? Math.max(now.coming, now.going) : 0;
    const kind = name === "Ge" ? "Germanium" : name === "H" ? "Hydrogen" : i < tool ? "Tool" : "Carbon";
    const fill = kind === "Carbon" ? paper.colour("coral") : paint(kind);
    return { x: x * cos + y * sin, deep: y * cos - x * sin, z: z - 5 * away ** 2, size: SIZE[name], fill, clear: 1 - away };
  });
  balls(paper, seen, TALL, MIDDLE);
}

/** The energy on the way, as it is and when it is pressed, and where the molecule is now. */
function energies(paper: Paper, way: Way, pushed: Way, step: number | undefined): void {
  const chart = new Energies(paper, [way[0]![0], way.at(-1)![0]], [-2, 1], [-2, -1, 0, 1], [4, 3, 2], "Distance to the tool");
  const isPressed = pushed.some(([, energy], index) => energy !== way[index]![1]);
  if (isPressed) chart.line(way, "quiet");
  chart.line(pushed, "coral");
  if (isPressed) chart.label("Not pressed", way.reduce((best, point) => (point[1] > best[1] ? point : best)), "quiet", -11);
  // Whether it is on its way.
  if (step === undefined) return;
  const at = Math.min(step, pushed.length - 1);
  chart.here([0, 1].map((side) => between(pushed.map((point) => point[side]!), at)) as Way[number]);
}
