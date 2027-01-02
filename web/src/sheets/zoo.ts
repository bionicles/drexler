// The zoo: short recordings of molecules on their way to a diamond, those that arrive and those that get lost.

import { moving } from "../benches/bench";
import { balls, type Course, seen } from "../benches/drawing";
import { picture } from "../benches/playing";
import { calm } from "../calm";
import { find, make } from "../dom";
import { type Facts, load } from "../engine";
import { Sheet } from "./sheet";

/** One recording, as `bench_zoo.py` writes it. Places are in hundredths of an ångström. */
export interface Clip extends Course {
  name: string;
  ending: "Works here" | "Fails" | "Fails here, needs a retest";
  says: string;
  /** How each atom is drawn: G germanium, T carbon of the tool, C other carbon, H hydrogen, * the two new carbon atoms. */
  kinds: string;
}

/** Hundredths of an ångström from top to bottom of a picture, and where its middle is. */
const TALL = 1350;
const MIDDLE = 330;
const NAMES: Record<string, string> = { G: "Germanium", T: "Tool", C: "Carbon", H: "Hydrogen" };

function card({ paints }: Facts, clip: Clip): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  const canvas = moving(`${clip.name}. ${clip.says}`, 0.8, (paper, seconds) => {
    const fill = (index: number) => (clip.kinds[index] === "*" ? paper.colour("coral") : paint(NAMES[clip.kinds[index]!]!));
    // Whoever wants no movement sees how it ends.
    const at = calm.matches ? clip.places.length - 1 : picture(seconds, clip.places.length);
    balls(paper, seen(clip, at, 0.5 * seconds, fill).map((ball) => ({ ...ball, size: 100 * ball.size })), TALL, MIDDLE);
  });
  const works = clip.ending === "Works here";
  return make(
    "article.animal",
    {},
    canvas,
    make("h3", {}, clip.name),
    make("p.ending", { "data-ending": works ? "works" : "fails" }, `${works ? "✓" : "✗"} ${clip.ending}`),
    make("p", {}, clip.says),
  );
}

/** Fills the sheet when it is opened for the first time. */
export class Zoo extends Sheet {
  private filled = false;

  constructor(private readonly facts: Facts) {
    super("zoo");
  }

  override show(): void {
    super.show();
    if (this.filled) return;
    this.filled = true;
    const cages = find(".cages", this.page);
    load<Clip[]>("zoo").then(
      (clips) => cages.replaceChildren(...clips.map((clip) => card(this.facts, clip))),
      () => {
        this.filled = false;
        cages.replaceChildren(make("p", {}, "The recordings did not arrive. Close this page and open it again."));
      },
    );
  }
}
