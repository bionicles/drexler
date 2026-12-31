// One whole round of a tool, step by step: how it is loaded, lays its pair, and becomes ready again, and where the hydrogen goes. The
// atoms and energies come from crates/apm-md/data, by way of bench_round.py.

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { rounded } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { balls, between, type Course, Energies, seen } from "./drawing";
import { machine } from "./machine";

/** One step, as the script writes it. */
export interface Step extends Course {
  name: string;
  says: string;
  /** How each atom is drawn: G germanium, T carbon of a tool, C other carbon, H hydrogen, * what the step is about. */
  kinds: string;
  /** What it has to climb, eV, by one accurate method and by a second one. */
  climb: number;
  second: number | null;
  /** The lowest wrong way that we know, eV above the beginning. */
  wrong?: number;
  /** In each picture, above the first one, eV. */
  energy: number[];
  /** Å from top to bottom of what there is to see. */
  tall: number;
  /** What drives it, if it does not go by itself in the mill. */
  drives?: "machine" | "heat";
}

/** A step takes so long, s, and then waits. */
const TAKES = 4;
const RESTS = 1.4;
/** Å around the atoms. */
const ROOM = 3.4;

export function round(facts: Facts, steps: Step[]): HTMLElement {
  const { exhaust: { climbs }, paints } = facts;
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const names: Record<string, string> = { G: "Germanium", T: "Tool", C: "Carbon", H: "Hydrogen" };
  let now = 0;
  let goesOn = true;
  let [since, shown] = [0, 0];

  const step = () => steps[now]!;
  /** Between which pictures it is. Those who want no movement see the middle of the way. */
  const at = () => {
    const last = step().places.length - 1;
    return last * (calm.matches ? 0.5 : Math.min(1, (shown - since) / TAKES));
  };
  const picture = moving("The atoms of this step, from the side", 0.85, (paper, seconds) => {
    shown = seconds;
    if (seconds - since > TAKES + RESTS) {
      since = seconds;
      if (goesOn) turnTo((now + 1) % steps.length);
    }
    const { kinds, tall } = step();
    const fill = (index: number) => (kinds[index] === "*" ? paper.colour("coral") : paint(names[kinds[index]!]!));
    balls(paper, seen(step(), at(), seconds, fill), tall + ROOM, 0);
  });
  const chart = moving("Energy from the beginning to the end of this step", 0.5, (paper) => {
    const { energy, drives } = step();
    const lowest = Math.min(...energy);
    const [low, high] = [lowest - 0.08 * (1 - lowest), Math.max(0.75, 1.1 * Math.max(...energy))];
    const unit = [0.2, 0.5, 1, 2].find((size) => (high - low) / size <= 6) ?? 2;
    const lines = Array.from({ length: 13 }, (_, n) => Number(((n - 6) * unit).toFixed(1))).filter((line) => line > low && line < high);
    const energies = new Energies(paper, [0, energy.length - 1], [low, high], lines, [], "From the beginning to the end of this step");
    if (!drives) {
      energies.level(climbs, "ink", [5, 4]);
      energies.label("More would be too slow", [0.7 * (energy.length - 1), climbs], "ink", -9);
    }
    energies.line(energy.map((value, index) => [index, value]), "coral");
    energies.here([at(), between(energy, at())]);
  });
  const glance = moving("What each step has to climb, against what would be too slow", 0.42, (paper) => hills(paper, steps, now, climbs));

  const [name, says] = [make("b", {}, ""), make("small", {}, "")];
  const [asks, climb, second, ends, end] = [make("dt", {}), make("dd", {}), make("dd", {}), make("dt", {}), make("dd", {})];
  const renew = () => {
    const { drives, energy } = step();
    write(name, `${now + 1}. ${step().name}`);
    write(says, step().says);
    write(asks, drives === "machine" ? "The machine puts in" : drives === "heat" ? "Heat has to bring, as we calculate it" : `It has to climb. ${rounded(climbs)} eV would do`);
    write(climb, `${rounded(step().climb)} eV`);
    write(second, drives === "machine" ? "The machine is strong enough" : step().second === null ? "Not calculated yet" : `${rounded(step().second!)} eV`);
    const last = energy.at(-1)!;
    write(ends, last < 0 ? "In the end, the energy is lower by" : "In the end, the energy is higher by");
    write(end, `${rounded(Math.abs(last))} eV`);
  };
  const pick = slider("Step of the round", { least: 1, most: steps.length, step: 1, value: 1 }, (value) => {
    now = value - 1;
    since = shown;
    return `${value} of ${steps.length}`;
  }, () => renew());
  const turnTo = (index: number) => {
    const input = pick.querySelector("input")!;
    input.value = String(index + 1);
    input.dispatchEvent(new Event("input"));
  };
  const box = bench(
    "Computed",
    "These are separate calculations, one for each step. A learned force field has also taken one tool through the whole round without a break and without heat, with the tool turned by 65 degrees before it lays its pair. A layer takes thousands of such rounds, and how its edges are laid is open. The atoms were not shaken by heat in these films, and only small pieces were calculated.",
    make("p", {}, name),
    picture,
    says,
    make("div.mixer.named", {}, pick),
    choice("Show", ["The whole round", "Only this step"], (index) => (goesOn = !index)),
    chart,
    make(
      "dl.figures",
      {},
      make("div", {}, asks, climb),
      make("div", {}, make("dt", {}, "A second accurate method says"), second),
      make("div", {}, ends, end),
    ),
    make("p", {}, "The whole round at a glance: what each step has to climb by itself. Full dots are by one accurate method, and rings by another."),
    glance,
    ...machine(facts, steps),
  );
  renew();
  return box;
}

/** For each step that has to go by itself, how high its hill is by both methods. */
function hills({ pen, width, height, colour }: Paper, steps: Step[], now: number, climbs: number): void {
  const [left, right, top, bottom] = [46, width - 8, 12, height - 24];
  const up = (energy: number) => bottom - (energy / 0.6) * (bottom - top);
  const across = (index: number) => left + ((index + 0.5) / steps.length) * (right - left);
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  pen.lineWidth = 1;
  for (const energy of [0, 0.2, 0.4]) {
    pen.strokeStyle = colour("line");
    pen.beginPath();
    pen.moveTo(left, up(energy));
    pen.lineTo(right, up(energy));
    pen.stroke();
    pen.fillStyle = colour("quiet");
    pen.textAlign = "right";
    pen.fillText(`${energy} eV`, left - 6, up(energy));
  }
  pen.strokeStyle = colour("ink");
  pen.setLineDash([5, 4]);
  pen.beginPath();
  pen.moveTo(left, up(climbs));
  pen.lineTo(right, up(climbs));
  pen.stroke();
  pen.setLineDash([]);
  pen.fillStyle = colour("ink");
  pen.textAlign = "left";
  pen.fillText("More would be too slow", left + 4, up(climbs) - 9);
  steps.forEach(({ climb, second, drives }, index) => {
    const x = across(index);
    pen.fillStyle = colour(index === now ? "ink" : "quiet");
    pen.textAlign = "center";
    pen.fillText(String(index + 1), x, bottom + 14);
    if (drives) return;
    pen.globalAlpha = index === now ? 1 : 0.6;
    pen.strokeStyle = colour("coral");
    pen.lineWidth = 2;
    pen.beginPath();
    pen.moveTo(x, bottom);
    pen.lineTo(x, up(climb));
    pen.stroke();
    pen.fillStyle = colour("coral");
    pen.beginPath();
    pen.arc(x, up(climb), 5, 0, 2 * Math.PI);
    pen.fill();
    if (second !== null) {
      pen.strokeStyle = colour("ink");
      pen.beginPath();
      pen.arc(x, up(second), 6.5, 0, 2 * Math.PI);
      pen.stroke();
    }
    pen.globalAlpha = 1;
  });
}
