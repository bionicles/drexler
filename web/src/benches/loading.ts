// How acetylene gets on to a tool. Its atoms come from crates/apm-md/scripts/recharge.py, and the energies from check_loading.py.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { barrier, pressed, takes, type Way } from "./crossing";

/** One part of the way, as the scripts write it. */
export interface Part {
  name: string;
  atoms: ("C" | "H" | "Ge")[];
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
/** Radii as they are drawn, Å: smaller than atoms are, so that one can see the bonds. */
const SIZE = { C: 0.8, H: 0.5, Ge: 1.05 };
/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 14.4;
const MIDDLE = -0.9;

const amount = (seconds: number) => {
  const [size, name] = ([[1, "seconds"], [1e-3, "milliseconds"], [1e-6, "microseconds"], [0, "nanoseconds"]] as const).find(([size]) => seconds >= size)!;
  if (seconds > 7200) return "hours";
  return `${rounded(Math.max(seconds / (size || 1e-9), 0.01))} ${name}`;
};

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
    write(long, amount(average));
    // All but one in so many have to be on when the roller lets go.
    const enough = average * Math.log(1 / roller.missed) <= roller.seconds;
    write(time, `${enough ? "Yes" : "No"}: the roller touches a tool for ${amount(roller.seconds)}, and hardly any may stay empty`);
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
  { pen, width, height, colour }: Paper,
  parts: Part[],
  now: { part: number; step: number; coming: number; going: number },
  seconds: number,
  paint: (name: string) => string,
): void {
  const { atoms: names, places } = parts[now.part]!;
  const tool = parts[0]!.atoms.length - 4;
  const before = Math.min(Math.floor(now.step), places.length - 2);
  const share = now.step - before;
  const scale = height / TALL;
  const turn = 0.5 + 0.35 * Math.sin(0.4 * seconds);
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  // Acetylene has two hydrogens on the tool, then one. Whoever comes last takes the last of them along.
  const kept = parts[0]!.atoms.length - now.part;
  const seen = names.map((name, i) => {
    const place = [0, 1, 2].map((axis) => {
      const [a, b] = [places[before]![3 * i + axis]!, places[before + 1]![3 * i + axis]!];
      return a + share * (b - a);
    }) as [number, number, number];
    const visits = now.part > 0 && (i > kept || (i === kept && now.going > 0));
    const away = visits ? Math.max(now.coming, now.going) : 0;
    const [x, y, z] = [place[0], place[1], place[2] - 5 * away ** 2];
    const kind = name === "Ge" ? "Germanium" : name === "H" ? "Hydrogen" : i < tool ? "Tool" : "Carbon";
    return { x: x * cos + y * sin, deep: y * cos - x * sin, z, size: SIZE[name], kind, clear: 1 - away };
  });
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1;
  for (const { x, z, size, kind, clear } of seen.sort((a, b) => b.deep - a.deep)) {
    pen.globalAlpha = clear;
    pen.beginPath();
    pen.arc(0.5 * width + x * scale, 0.5 * height - (z - MIDDLE) * scale, size * scale, 0, 2 * Math.PI);
    pen.fillStyle = kind === "Carbon" ? colour("coral") : paint(kind);
    pen.fill();
    pen.stroke();
  }
  pen.globalAlpha = 1;
}

/** The energy on the way, as it is and when it is pressed, and where the molecule is now. */
function energies({ pen, width, height, colour }: Paper, way: Way, pushed: Way, step: number | undefined): void {
  const [left, right, top, bottom] = [40, width - 8, 10, height - 34];
  const [far, near] = [way[0]![0], way.at(-1)![0]];
  const [low, high] = [-2, 1];
  const across = (apart: number) => left + ((far - apart) / (far - near)) * (right - left);
  const up = (energy: number) => bottom - ((energy - low) / (high - low)) * (bottom - top);
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  pen.fillStyle = colour("quiet");
  for (const energy of [-2, -1, 0, 1]) {
    pen.strokeStyle = colour("line");
    pen.lineWidth = 1;
    pen.beginPath();
    pen.moveTo(left, up(energy));
    pen.lineTo(right, up(energy));
    pen.stroke();
    pen.textAlign = "right";
    pen.fillText(`${energy < 0 ? "−" : ""}${Math.abs(energy)} eV`, left - 5, up(energy));
  }
  pen.textAlign = "center";
  for (const apart of [4, 3, 2]) pen.fillText(`${apart} Å`, across(apart), bottom + 12);
  pen.fillText("Distance to the tool", 0.5 * (left + right), bottom + 27);
  const line = (points: Way, name: "quiet" | "coral") => {
    pen.strokeStyle = colour(name);
    pen.lineWidth = 2;
    pen.lineJoin = "round";
    pen.save();
    pen.beginPath();
    pen.rect(left, 0, right - left, bottom);
    pen.clip();
    pen.beginPath();
    for (const [apart, energy] of points) pen.lineTo(across(apart), up(energy));
    pen.stroke();
    pen.restore();
  };
  const isPressed = pushed.some(([, energy], index) => energy !== way[index]![1]);
  if (isPressed) line(way, "quiet");
  line(pushed, "coral");
  const label = (text: string, [apart, energy]: Way[number], name: "ink" | "quiet", below: number) => {
    pen.fillStyle = colour(name);
    pen.fillText(text, across(apart), up(energy) + below);
  };
  const peak = (points: Way) => points.reduce((best, point) => (point[1] > best[1] ? point : best));
  if (isPressed) label("Not pressed", peak(way), "quiet", -11);
  // Whether it is on its way, and still in the picture.
  if (step === undefined) return;
  const before = Math.min(Math.floor(step), pushed.length - 2);
  const share = Math.min(1, step - before);
  const [apart, energy] = [0, 1].map((side) => pushed[before]![side]! + share * (pushed[before + 1]![side]! - pushed[before]![side]!)) as [number, number];
  if (energy < low) return;
  pen.beginPath();
  pen.arc(across(apart), up(energy), 6, 0, 2 * Math.PI);
  pen.fillStyle = colour("coral");
  pen.fill();
  pen.strokeStyle = colour("paper");
  pen.stroke();
}
