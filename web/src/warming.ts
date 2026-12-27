// How much warmer the cooling water gets, by two estimates: a small card, while the narrator compares them. The tour shows it,
// and so does the film.

import { make } from "./dom";
import type { Facts } from "./engine";
import { line } from "./prices";

/** The line that compares them. */
const LINE = "water";
/** Shares of that line: when the card appears, and when the narrator comes to each estimate. */
const APPEARS = 0.46;
const TOLD: [from: number, to: number][] = [
  [0.5, 0.71],
  [0.71, 1],
];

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
  const { start, end } = line(timeline, LINE);
  const at = (share: number) => start + share * (end - start);
  const names = ["Drexler\u2019s estimate", "Our estimate"];
  return {
    title: "How much warmer the water gets",
    estimates: warming.map((kelvin, index) => ({
      name: names[index]!,
      warmer: `+${Math.round(kelvin)} \u00b0C`,
      told: [at(TOLD[index]![0]), at(TOLD[index]![1])],
    })),
    shown: [at(APPEARS), end + 0.3],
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
