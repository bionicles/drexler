import { expect, test } from "bun:test";
import timeline from "../../narration/timeline.json";
import type { Experiment, Programme, Timeline } from "./engine";
import { mentioned, prices } from "./prices";

const experiment = (id: string, cost: [number, number]) => ({ id, name: `Try ${id}`, cost }) as Experiment;
const step = (experiment: string) => ({ experiment, price: 1, when: [0, 1] as [number, number], bad: 0 });

test("the list follows the plan and adds up", () => {
  const plan = { steps: [step("b"), step("a")], months: 25 } as Programme;
  const list = prices(plan, [experiment("a", [3e3, 2e4]), experiment("b", [2e6, 7e6])]);
  expect(list.items).toEqual([
    { name: "Try b", cost: "$2 million to $7 million" },
    { name: "Try a", cost: "$3,000 to $20,000" },
  ]);
  expect(list.total).toBe("All 2: $2 million to $7 million, in about 2 years");
});

test("the list is on show for long enough", () => {
  const [from, to] = mentioned(timeline as unknown as Timeline);
  expect(to - from).toBeGreaterThan(5);
});
