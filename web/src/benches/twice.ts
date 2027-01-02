// One tool that goes through its round twice and lays two pairs on the same piece of diamond, in one film. The picture includes atoms outside the active group. See crates/apm-md/data/two_rounds.xyz, by way of bench_twice.py.

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { bench, choice, moving, slider } from "./bench";
import { balls, type Course, seen } from "./drawing";

/** The film, as the script writes it. Places are in hundredths of an ångström. */
export interface Twice extends Course {
  /** How each atom is drawn: G germanium, T carbon of the tool, C other carbon, H hydrogen, * the pairs that are laid. */
  kinds: string;
  /** From which picture on something happens, in which round, and what it is. */
  stages: { at: number; turn: number; says: string }[];
}

/** Hundredths of an ångström from top to bottom of the picture, and where its middle is. */
const TALL = 3900;
const MIDDLE = 1250;
/** Pictures a second, and seconds that it rests in the end. */
const PACE = 5;
const RESTS = 4;
const NAMES: Record<string, string> = { G: "Germanium", T: "Tool", C: "Carbon", H: "Hydrogen" };

/** What happens at a picture. */
function stage({ stages }: Twice, at: number): Twice["stages"][number] {
  return stages.findLast((stage) => stage.at <= at + 1e-6)!;
}

export function twice({ paints }: Facts, film: Twice): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const last = film.places.length - 1;
  // Whoever wants no movement begins at a picture in which the first pair lands.
  let [at, runs] = [calm.matches ? film.stages[5]!.at + 12 : 0, !calm.matches];
  let [before, rested] = [0, 0];

  const picture = moving("One tool lays two pairs of carbon atoms on the same piece of diamond", 1, (paper, seconds) => {
    const passed = Math.max(0, seconds - before);
    before = seconds;
    if (runs) {
      at = Math.min(last, at + PACE * passed);
      rested = at === last ? rested + passed : 0;
      if (rested > RESTS) at = 0;
      show();
    }
    const fill = (index: number) => (film.kinds[index] === "*" ? paper.colour("coral") : paint(NAMES[film.kinds[index]!]!));
    const atoms = seen(film, at, 0.5 * seconds, fill).map((ball) => ({ ...ball, size: 100 * ball.size }));
    balls(paper, atoms, TALL, MIDDLE);
  });

  const [name, says] = [make("b", {}, ""), make("small", { "aria-live": "off" }, "")];
  const tell = () => {
    const now = stage(film, at);
    write(name, now.turn ? "Second round" : "First round");
    write(says, now.says.includes("Heat") ? "The neighbours have to let go first. We guided the atoms here so the last two bonds could close." : now.says);
  };
  const pick = slider("Picture", { least: 0, most: last, step: 1, value: Math.round(at) }, (value) => {
    at = value;
    return `${value + 1} of ${last + 1}`;
  }, () => {
    runs = false;
    (modes.querySelectorAll("input")[1] as HTMLInputElement).checked = true;
    tell();
  });
  const [input, output] = [pick.querySelector("input")!, pick.querySelector("output")!];
  const show = () => {
    input.value = String(Math.round(at));
    write(output, `${Math.round(at) + 1} of ${last + 1}`);
    tell();
  };
  const modes = choice("Playback", ["Play", "Pause"], (index) => (runs = !index));
  tell();
  return bench(
    "Computed",
    "This test uses a smooth wall to prepare the ring without heat. Printing needs the same ring from the lock. This cycle has yet to be tested in a laboratory.",
    make("p", {}, name),
    picture,
    says,
    modes,
    make("div.mixer.named", {}, pick),
    make("p", {}, make("small", {}, `We tracked all ${film.atoms.length} atoms. Only the groups working together entered each calculation. Three pairs were in place at the start. We guided the second new pair into its last two bonds.`)),
    make("p", {}, make("small", {}, "On a deeper piece we had to help both pairs. Heat alone looks too slow there. In two slabs without edges, as stiff as a real block, it looks fast enough. The layer experiment shows the times.")),
  );
}
