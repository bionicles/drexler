import { expect, test } from "bun:test";
import timeline from "../../narration/timeline.json";
import { pages } from "./captions";
import type { Line } from "./engine";

const lines = timeline.chapters.flatMap((chapter) => chapter.lines) as unknown as Line[];
const text = (words: Line["words"]) => words.map(([word]) => word).join(" ");

test("pages keep every word in order and fit on a phone", () => {
  for (const line of lines) {
    const cut = pages(line);
    expect(cut.map(text).join(" ")).toBe(text(line.words));
    for (const page of cut) expect(text(page).length).toBeLessThanOrEqual(90);
  }
});

test("pages end where a reader would breathe", () => {
  for (const page of lines.flatMap(pages)) expect(text(page)).toMatch(/[.?!,:;]$/);
});
