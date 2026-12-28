// How much warmer the cooling water gets, by two estimates: a small card, while the narrator compares them. The tour shows it,
// and so does the film.

import { make } from "./dom";
import type { Facts } from "./engine";
import { line } from "./prices";

/** The line that compares them. */
const LINE = "water";
/** Words in it with which the narrator comes to each estimate, and to something else after the last. */
const WORDS = ["drexler", "ours", "acetylene"];
/** How long before its first word an estimate is marked, and how long before that the card appears, s. */
const EARLY = 0.3;
const APPEARS = 0.8;

/** One estimate, and when it is talked about. */
export interface Estimate {
  name: string;
  warmer: string;
  told: [from: number, to: number];
}

/** The whole card, ready to print. */
export interface Warming {
  title: string;
  estimates: Estimate[];
  shown: [from: number, to: number];
}

export function warming({ warming, timeline }: Pick<Facts, "warming" | "timeline">): Warming {
  const { words } = line(timeline, LINE);
  const marks = WORDS.map((wanted) => {
    const found = words.find(([text]) => text.toLowerCase().startsWith(wanted));
    if (!found) throw new Error(`the narrator does not say "${wanted}" in the line "${LINE}", which a card goes by`);
    return found[1] - EARLY;
  });
  const names = ["Drexler\u2019s estimate", "Our estimate"];
  return {
    title: "How much warmer the water gets",
    estimates: warming.map((kelvin, index) => ({
      name: names[index]!,
      warmer: `+${Math.round(kelvin)} \u00b0C`,
      told: [marks[index]!, marks[index + 1]!],
    })),
    shown: [marks[0]! - APPEARS, marks.at(-1)! + EARLY],
  };
}

/** Puts the card into `box`, and returns what keeps it up to date. */
export function warmingCard(box: HTMLElement, facts: Facts): (t: number, touring: boolean) => void {
  const { title, estimates, shown } = warming(facts);
  const rows = estimates.map(({ name, warmer }) => make("li", {}, make("span", {}, name), make("b", {}, warmer)));
  box.append(make("h2", {}, title), make("ul", {}, ...rows));
  const within = (t: number, [from, to]: [number, number]) => t >= from && t < to;
  return (t, touring) => {
    const visible = touring && within(t, shown);
    if (box.hidden === visible) box.hidden = !visible;
    rows.forEach((row, index) => row.classList.toggle("told", within(t, estimates[index]!.told)));
  };
}
