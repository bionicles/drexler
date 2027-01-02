import { make, write } from "../dom";
import type { Facts } from "../engine";
import { rounded } from "../format";
import { bench, moving, slider } from "./bench";
import { balls, seen } from "./drawing";
import type { Step } from "./round";

export function loading({ paints, lock }: Facts, steps: Step[]): HTMLElement {
  const approach = steps[0]!;
  const ring = approach.ring!;
  const dark = matchMedia("(prefers-color-scheme: dark)");
  let index = 0;
  const energy = make("p", { "aria-live": "polite" });
  const last = approach.energy.length;
  const picture = moving("Two carbons approach one germanium, then a separate test of ring closure", 0.65, (paper, seconds) => {
    const fill = (i: number, atom: string) => {
      if (i >= 37) return paper.colour("coral");
      const name = atom === "Ge" ? "Germanium" : atom === "H" ? "Hydrogen" : "Tool";
      return paints.find(p => p.name === name)![dark.matches ? "dark" : "light"];
    };
    balls(paper, seen(index < last ? approach : ring, index < last ? index : index - last, seconds, fill), 13, 0);
  });
  const renew = () => {
    const [part, i] = index < last ? [approach, index] : [ring, index - last];
    write(energy, `${part.name}. Picture ${i + 1} lies ${part.energy[i]!.toFixed(3)} eV from its own starting point.`);
  };
  const pick = slider("Checked picture", { least: 1, most: last + ring.energy.length, step: 1, value: 1 },
    v => { index = v - 1; return v <= last ? "Approach " + v : "Ring " + (v - last); }, renew);
  renew();
  return bench("Computed", "Two separate paths without a push. They start at different spacings. No prompt ring formed in 96 short simulated shots. Sixty molecules left and 36 were undecided.",
    make("p", {}, `At ${lock.room} K in the lock the head must catch the molecule by itself. The four incoming atoms are coral.`),
    picture, make("div.mixer.named", {}, pick), energy,
    make("p", {}, `On a smaller cut the largest sampled rises on approach are ${rounded(approach.climb!)} and ${rounded(approach.second!)} eV. In the separate ring test the climb is ${rounded(ring.climb!)} eV. Neither test tells us how often the ring forms.`));
}
