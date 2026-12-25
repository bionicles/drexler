// The price list: every experiment with what it costs, in the order in which the money tells most. The tour shows it
// while the narrator talks about it, and so does the film.

import type { Experiment, Programme, Timeline } from "./engine";
import { dollars } from "./format";

/** Enough for all of them, dollars. */
export const EVERYTHING = 1e9;

/** One line of the list. */
export interface Item {
  name: string;
  cost: string;
}

/** The whole list, ready to print. */
export interface Prices {
  title: string;
  items: Item[];
  total: string;
}

/** From one sum to another: "$3,000 to $20,000". */
export function between([low, high]: [number, number]): string {
  return `${dollars(low)} to ${dollars(high)}`;
}

/** What `plan` buys, line by line. */
export function prices(plan: Programme, experiments: Experiment[]): Prices {
  const bought = plan.steps.map((step) => experiments.find(({ id }) => id === step.experiment)!);
  const sum = (end: 0 | 1) => bought.reduce((total, { cost }) => total + cost[end], 0);
  return {
    title: `${bought.length} experiments, those that tell most for each dollar first`,
    items: bought.map(({ name, cost }) => ({ name, cost: between(cost) })),
    total: `All ${bought.length}: ${between([sum(0), sum(1)])}, in about ${Math.round(plan.months / 12)} years`,
  };
}

/** Which part of the list the narrator is talking about: so many lines at the top, or the sum below all of them. */
export type Part = { first: number } | "total";

/** The parts that some sentences are about. */
const ABOUT: Record<string, Part> = { cheap: { first: 3 }, total: "total" };

/** When the narrator talks about a part of the list, and which. */
export function parts({ chapters }: Pick<Timeline, "chapters">): { span: [from: number, to: number]; part: Part }[] {
  const lines = chapters.flatMap((chapter) => chapter.lines);
  return lines.flatMap(({ id, start, end }) => (ABOUT[id] ? [{ span: [start, end], part: ABOUT[id] }] : []));
}

/** When the narrator talks about the list: from just before it is first mentioned to when the subject changes. */
export function mentioned({ chapters }: Pick<Timeline, "chapters">): [from: number, to: number] {
  const lines = chapters.flatMap((chapter) => chapter.lines);
  const first = lines.findIndex(({ id }) => id === "next");
  const after = lines.findIndex(({ id }) => id === "yours");
  const word = lines[first]!.words.find(([text]) => text.startsWith("experiments"))!;
  return [word[1] - 0.8, lines[after]!.start - 0.3];
}
