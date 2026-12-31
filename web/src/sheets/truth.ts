// "What's real?": every claim the tour makes, how well it is supported, and what is still missing.

import { SIGHTS } from "../benches";
import { offer } from "../benches/bench";
import { make } from "../dom";
import type { Evidence, Gap } from "../engine";
import type { Sheet } from "./sheet";

const REPOSITORY = "https://github.com/bionicles/drexler";

/** Levels of support, strongest first: how full the mark is, and what the word means. */
const LEVELS: Record<Evidence, [share: number, meaning: string]> = {
  Demonstrated: [1, "Done in a laboratory or in industry."],
  Calculated: [0.75, "Follows from established physics, and a test in our code reproduces it."],
  Simulated: [0.5, "Computed here with a published model that has known limits."],
  Assumed: [0.25, "Our own design choice. Plausible, but nobody has built it."],
  Open: [0, "Not known. It needs research first."],
};

export function fillTruth(sheet: Sheet, gaps: Gap[]): void {
  const chapters = [...new Set(gaps.map((gap) => gap.chapter))];
  sheet.page.replaceChildren(
    make(
      "p.lead",
      {},
      "Nobody has built this factory. That small machines can run fast follows from simple mechanics. One laboratory has placed carbon on silicon with a tool. We know of nobody who has done it on diamond. Many steps are still open questions. Here is each one.",
    ),
    make(
      "p.links",
      {},
      make("button.plain", { type: "button", "data-roadmap": "" }, "What would it take to find out?"),
      make("button.plain", { type: "button", "data-transcript": "" }, "Read the tour"),
      make("a", { href: REPOSITORY }, "Source code and calculations"),
      make("a", { href: `${REPOSITORY}/tree/main/crates/apm-md/data/trials` }, "Our trials with heat, good and bad"),
    ),
    make(
      "dl.levels",
      {},
      ...(Object.keys(LEVELS) as Evidence[]).map((level) =>
        make("div", {}, make("dt", {}, mark(level)), make("dd", {}, LEVELS[level][1])),
      ),
    ),
    ...chapters.map((chapter) =>
      make(
        "section",
        {},
        make("h3", {}, chapter),
        ...gaps.filter((gap) => gap.chapter === chapter).map(entry),
      ),
    ),
    make(
      "footer",
      {},
      make("p", {}, "After K. Eric Drexler, ", make("em", {}, "Radical Abundance"), " (2013), chapter 10."),
      ...(
        [
          ["/blob/main/docs/ENGINEERING.md", "Can it be made? Margins, parts, the way up, and prices"],
          ["/blob/main/docs/STRATEGIES.md", "Three of the missing inventions, and rival ideas for them"],
        ] as const
      ).map(([path, title]) => make("p", {}, make("a", { href: REPOSITORY + path }, title))),
    ),
  );
}

function entry(gap: Gap): HTMLElement {
  return make(
    "details",
    {},
    make("summary", {}, make("span.title", {}, gap.title), mark(gap.evidence)),
    make(
      "dl",
      {},
      make("dt", {}, "What you see"),
      make("dd", {}, gap.shown),
      make("dt", {}, "What is missing"),
      make("dd", {}, gap.missing),
      make("dt", {}, "What would settle it"),
      make("dd", {}, gap.closes_with),
    ),
    ...(gap.title in SIGHTS ? [offer("Show me", SIGHTS[gap.title]!)] : []),
  );
}

/** A disc filled as far as the evidence goes, and the word for it. */
function mark(level: Evidence): HTMLElement {
  const disc = make("i", {});
  const [share] = LEVELS[level];
  if (share) disc.style.background = `conic-gradient(currentColor ${share}turn, transparent 0)`;
  return make("span.mark", {}, disc, level);
}
