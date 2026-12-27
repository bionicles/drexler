import { expect, test } from "bun:test";
import timeline from "../../narration/timeline.json";
import type { Timeline } from "./engine";
import { line } from "./prices";
import { warming } from "./warming";

const told = timeline as unknown as Timeline;

test("each estimate is marked when the narrator says how many degrees it is", () => {
  const { estimates, shown } = warming({ warming: [8.67, 27.8], timeline: told });
  expect(estimates.map(({ warmer }) => warmer)).toEqual(["+9 \u00b0C", "+28 \u00b0C"]);
  const { words } = line(told, "water");
  for (const [index, word] of ["nine", "twenty-eight"].entries()) {
    const [, start, end] = words.find(([text]) => text.toLowerCase().startsWith(word))!;
    const [from, to] = estimates[index]!.told;
    expect(shown[0] < from && from < start && end < to && to < shown[1]).toBe(true);
  }
});
