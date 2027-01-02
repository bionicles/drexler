// One whole round of a tool, step by step: how it is loaded, lays its pair, and becomes ready again, and where the hydrogen goes. The
// atoms and energies come from crates/apm-md/data, by way of bench_round.py.

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { rounded } from "../format";
import { bench, choice, moving, plot, slider } from "./bench";
import { balls, between, colours, type Course, Energies, seen } from "./drawing";
import type { Cut } from "./closing";
import { sequences } from "./states";
import { machine } from "./machine";

/** One step, as the script writes it. */
export interface Step extends Course {
  ring?: Step;
  peaks?: number[];
  lifts?: number[];
  short?: number[];
  reset?: number;
  forces?: number[];
  closing?: Cut[];
  transferUnchecked?: boolean;
  crystal?: boolean;
  cap?: boolean;
  name: string;
  says: string;
  /** How each atom is drawn: G germanium, T carbon of a tool, C other carbon, H hydrogen, * what the step is about. */
  kinds: string;
  /** What it has to climb, eV, by one accurate method and by a second one. */
  climb: number | null;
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

export function round(facts: Facts, source: Step[]): HTMLElement {
  const steps = sequences(source);
  const { paints } = facts;
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const names: Record<string, string> = { G: "Germanium", T: "Tool", C: "Carbon", H: "Hydrogen" };
  let now = 0;
  let goesOn = true;
  let [since, shown] = [0, 0];

  const step = () => steps[now]!;
  const relative = () => step().energy.map((value) => value - step().energy[0]!);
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
    const fill = (index: number, atom: string) => atom === "H" ? paint("Hydrogen") : (kinds[index] === "*" ? paper.colour("coral") : paint(names[kinds[index]!]!));
    balls(paper, seen(step(), at(), seconds, fill), step().closing ? Math.max(tall, 12) + ROOM : tall + ROOM, 0);
  });
  const chart = moving("Energy from the beginning to the end of this step", 0.5, (paper) => {
    const energy = relative();
    const lowest = Math.min(...energy);
    const [low, high] = [lowest - 0.08 * (1 - lowest), Math.max(0.75, 1.1 * Math.max(...energy))];
    const unit = [0.2, 0.5, 1, 2].find((size) => (high - low) / size <= 6) ?? 2;
    const lines = Array.from({ length: 13 }, (_, n) => Number(((n - 6) * unit).toFixed(1))).filter((line) => line > low && line < high);
    const energies = new Energies(paper, [0, energy.length - 1], [low, high], lines, []);
    if (step().transferUnchecked) {
      energy.forEach((value, i) => energies.here([i, value]));
      return;
    }
    energies.line(energy.map((value, index) => [index, value]), "coral");
    energies.here([at(), between(energy, at())]);
  });
  const [name, says] = [make("b", {}, ""), make("small", {}, "")];
  const [asks, climb, second, ends, end] = [make("dt", {}), make("dd", {}), make("dd", {}), make("dt", {}), make("dd", {})];
  const renew = () => {
    const { climb: rise, closing, wrong, cap } = step();
    const energy = relative();
    write(name, `${now + 1}. ${step().name}`);
    const { peaks, lifts, reset } = step();
    const status = peaks && lifts ? `The highest samples on the three pushes are ${peaks.map(v => rounded(v, 3)).join(", ")} nN. On the way out they are ${lifts.map(v => rounded(v, 3)).join(", ")} nN. We allow ${facts.drum.force} nN.`
      : reset ? `One short interval averages ${rounded(reset, 3)} nN against a limit of ${facts.drum.force} nN.`
      : closing ? "Too slow on small pieces with edges, fast enough in slabs without."
      : wrong !== undefined ? `We assume the tool could stick to the crystal over a ${wrong} eV climb.`
      : cap ? "" : "Time to finish this step is not known.";
    write(says, [step().says, status].filter(Boolean).join(" "));
    write(asks, closing ? "Small cut, largest climb" : "Largest sampled climb");
    write(climb, rise === null ? "Not known" : `${rounded(rise, 3)} eV`);
    write(second, step().second === null ? "Not calculated yet" : `${rounded(step().second!)} eV`);
    const last = energy.at(-1)!;
    write(ends, last < 0 ? "Net energy decrease" : "Net energy increase");
    write(end, `${rounded(Math.abs(last), 4)} eV`);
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
    "Each step models a small group of atoms without thermal motion. The paths may miss barriers between frames. The three placements used a smooth wall for loading.",
    make("p", {}, make("b", {}, "Chance of finishing a round or block"), " — Not known"),
    make("small", {}, "In a slab without edges one head placed three pairs. Here it fills the gap between the first two. The small piece that follows is a separate test. Loading in the lock, inspection and resetting the takers still need testing."),
    make("p", {}, name),
    picture,
    colours("Teal marks the tool or a hydrogen carrier. Grey marks the surface."),
    says,
    make("div.mixer.named", {}, pick),
    choice("Playback", ["Play all steps", "Repeat this step"], (index) => (goesOn = !index)),
    plot(chart, "Energy from start (eV)", "Progress through this step", "Each step starts at zero. Separate dots mark pictures that skip a hydrogen transfer."),
    make(
      "dl.figures",
      {},
      make("div", {}, asks, climb),
      make("div", {}, make("dt", {}, "Second method"), second),
      make("div", {}, ends, end),
    ),
    ...machine(facts, source),
  );
  renew();
  return box;
}
