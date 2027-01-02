// The table of contents: a plan of both machines with a number for each chapter, and the chapters with their times.

import { make } from "../dom";
import type { Timeline } from "../engine";
import type { Sheet } from "./sheet";

/** Where on the plan each chapter takes place, in units of its view box. */
const PLACES: Record<string, [x: number, y: number]> = {
  button: [147, 30],
  build: [130, 62],
  dive: [96, 62],
  blocks: [76, 30],
  works: [62, 62],
  mill: [48, 30],
  molecules: [34, 62],
  heat: [16, 30],
  recycle: [204, 62],
  materials: [262, 30],
  real: [172, 62],
};
const SIZE: [width: number, height: number] = [280, 92];

/** Both machines from the side: what stands behind the factory, its mills, shelves and chambers, the dock, and the recycler. */
const PLAN = `<svg viewBox="0 0 ${SIZE.join(" ")}" aria-hidden="true">
  <path class="ground" d="M4 84.5H276"/>
  <path class="wall" d="M6 14H26V84H6ZM30 14H118V84H30ZM118 14H164V84H118ZM186 14H232V84H186ZM232 14H274V84H232Z"/>
  <path class="line" d="M54 14V84M69 14V84M84 14V84M84 37.3H118M84 60.7H118M107 14V84M100 14V84M100 21.8H107M100 29.5H107M100 45H107M100 53H107M100 68.5H107M100 76H107M189 21H229M194 21V38L199 43V49M222 21V38L217 43V49M232 59H274M238 23H251V30H238ZM244 30V39M236 39H252V43H236ZM236 53H252M257 48H271V56H257ZM10 24H22M10 34H22M10 44H22M10 54H22M10 64H22M10 74H22"/>
  <path class="car" d="M124 80q0-6 6-7l5-5h11l7 5q5 1 5 7ZM192 80q0-6 6-7l5-5h11l7 5q5 1 5 7Z"/>
</svg>`;

export class Contents {
  private readonly places: [plan: HTMLElement, entry: HTMLElement][];
  private current: number | undefined;

  /** `watch` goes to a moment of the tour. */
  constructor(sheet: Sheet, { chapters }: Timeline, watch: (t: number) => void) {
    const plan = make("div.plan", {});
    plan.innerHTML = PLAN;
    this.places = chapters.map(({ id, title, start }, index) => {
      const number = String(index + 1);
      const [x, y] = PLACES[id] ?? [0, 0];
      const [left, top] = [(100 * x) / SIZE[0], (100 * y) / SIZE[1]];
      const place = make("button.dot", { type: "button", tabindex: "-1", "aria-hidden": "true", title, style: `left:${left}%;top:${top}%` }, number);
      const time = make("time", { "data-start": String(start) });
      const entry = make("button", { type: "button" }, make("b", {}, number), make("span", {}, title), time);
      for (const button of [place, entry]) button.addEventListener("click", () => watch(start));
      return [place, entry];
    });
    plan.append(...this.places.map(([place]) => place));
    const list = make("ol.contents", {}, ...this.places.map(([, entry]) => make("li", {}, entry)));
    const help = make("p.help", {}, "On the right, the service bay returns whole bodies. Rejected material goes to the crusher and oven. Drag to turn. Pinch or scroll to zoom. To move sideways, drag with two fingers, the right mouse button or Shift. Double-tap to reset.");
    sheet.page.replaceChildren(make("div.map-scroll", {}, plan), list, help);
  }

  /** Marks the chapter that is playing. */
  update(chapter: number): void {
    if (chapter === this.current) return;
    this.current = chapter;
    this.places.forEach((pair, index) => {
      for (const element of pair) {
        if (index === chapter) element.setAttribute("aria-current", "true");
        else element.removeAttribute("aria-current");
      }
    });
  }
}
