// How acetylene gets on to a tool. Its atoms come from crates/apm-md/scripts/recharge.py, and the energies from check_loading.py.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, moving, plot, slider, type Paper } from "./bench";
import { barrier, enough, pressed, takes, type Way } from "./crossing";
import { balls, between, colours, type Course, Energies, seen } from "./drawing";

/** One part of the way, as the scripts write it. */
export interface Part extends Course {
  name: string;
  apart: number[];
  /** Energies that were checked with the better method: at which step, and eV. */
  checked: [step: number, energy: number][];
}

/** Steps a second, and how long whatever comes or goes takes for that, s. */
const STEPS = 6;
const COMES = 0.9;
const RESTS = 1;
/** Å from top to bottom of the picture, and where its middle is. */
const TALL = 14.4;
const MIDDLE = -0.9;

export function loading({ pocket: [grip], exhaust: { missed }, stays, paints, warm }: Facts, parts: Part[]): HTMLElement {
  const comes = parts[0]!;
  const way: Way = comes.checked.map(([step, energy]) => [comes.apart[step]!, energy]);
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  let force = 0;
  let penalty = grip;
  // The coldest place of a mill.
  let kelvin = warm[0];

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
    position = now;
    atoms(paper, parts, now, seconds, paint);
    write(says, SAYS[now.part]!);
  });
  let position: ReturnType<typeof at> | undefined;
  const chart = moving("Energy of the acetylene on its way to the tool", 0.6, (paper, seconds) => {
    const now = position ?? at(seconds || 10.5 / STEPS);
    energies(paper, way, pressed(way, force), now.part ? undefined : now.step);
  });
  const says = make("small", {}, "");
  const [left, long, time] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const climb = barrier(pressed(way, force)) + penalty;
    write(left, `${rounded(climb, 3)} eV`);
    write(long, moment(takes(climb, kelvin)));
    // All but one in so many have to be on when the roller lets go.
    write(time, `${enough(climb, kelvin, { seconds: stays, missed }) ? "Yes" : "No"}. At the daily pace the roller touches the tool for ${rounded(stays * 1e6, 3)} µs`);
  };
  const box = bench(
    "Computed",
    "The graph follows a free molecule. We still need to calculate how the pocket opens.",
    picture,
    says,
    colours("Teal is the tool."),
    plot(chart, "Energy from start (eV)", "Distance to tool (Å)", "Acetylene loading only. The solid curve includes the selected push. Dashes show the unpressed path when they differ. The dot follows loading. The results add the cost of opening the pocket to the largest climb on the solid curve."),
    make(
      "div.mixer.named",
      {},
      slider("Roller force", { least: 0, most: 1.5, step: 0.05, value: 0 }, (value) => {
        force = value;
        return `${rounded(value)} nN`;
      }, () => renew()),
      slider("Assumed cost to open the pocket before the peak", { least: 0, most: 1.1, step: 0.01, value: penalty }, (value) => `${rounded((penalty = value), 3)} eV`, () => renew()),
      slider("Temperature", { least: 100, most: 500, step: 0.05, value: kelvin }, (value) => `${(kelvin = value)} K`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Combined energy barrier"), left),
      make("div", {}, make("dt", {}, "Mean loading time"), long),
      make("div", {}, make("dt", {}, "Is that fast enough?"), time),
    ),
  );
  renew();
  return box;
}

const SAYS = [
  "Acetylene approaches from below and bonds to both germanium atoms.",
  "A second tool removes one hydrogen atom. The sampled energies fall, but the transfer itself is untested.",
  "A third tool takes the other hydrogen. We still need the energy at the instant it changes hands.",
];

/** The end of the tool and what comes to it, from the side. */
function atoms(
  paper: Paper,
  parts: Part[],
  now: { part: number; step: number; coming: number; going: number },
  seconds: number,
  paint: (name: string) => string,
): void {
  const tool = parts[0]!.atoms.length - 4;
  // Acetylene has two hydrogens on the tool, then one. Whoever comes last takes the last of them along.
  const kept = parts[0]!.atoms.length - now.part;
  const fill = (index: number, name: string) =>
    name === "Ge" ? paint("Germanium") : name === "H" ? paint("Hydrogen") : index < tool ? paint("Tool") : paper.colour("coral");
  const all = seen(parts[now.part]!, now.step, seconds, fill).map((ball, index) => {
    const visits = now.part > 0 && (index > kept || (index === kept && now.going > 0));
    const away = visits ? Math.max(now.coming, now.going) : 0;
    return { ...ball, z: ball.z - 5 * away ** 2, clear: 1 - away };
  });
  balls(paper, all, TALL, MIDDLE);
}

/** The energy on the way, as it is and when it is pressed, and where the molecule is now. */
function energies(paper: Paper, way: Way, pushed: Way, step: number | undefined): void {
  const low = Math.floor(Math.min(-1, ...pushed.map(([, energy]) => energy)));
  const lines = Array.from({ length: 2 - low }, (_, n) => low + n);
  const chart = new Energies(paper, [way[0]![0], way.at(-1)![0]], [low, 1], lines, [4, 3, 2]);
  const isPressed = pushed.some(([, energy], index) => energy !== way[index]![1]);
  if (isPressed) chart.line(way, "quiet");
  chart.line(pushed, "coral");
  // Whether it is on its way.
  if (step === undefined) return;
  const at = Math.min(step, pushed.length - 1);
  chart.here([0, 1].map((side) => between(pushed.map((point) => point[side]!), at)) as Way[number]);
}
