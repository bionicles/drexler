// The price list on the page, over the picture.

import { find, make } from "./dom";
import { clamp } from "./ease";
import { programme, type Facts } from "./engine";
import { EVERYTHING, mentioned, parts, prices } from "./prices";

/** Shows the list while the narrator talks about it. */
export class PriceList {
  private readonly box = find("#prices");
  private readonly list: HTMLElement;
  private readonly times: [number, number];
  /** What to mark, and when. */
  private readonly marks: { span: [number, number]; marked: Element[] }[];
  /** Whether the viewer scrolls it by hand. */
  private held = false;

  constructor({ timeline, experiments }: Facts) {
    this.times = mentioned(timeline);
    const { title, items, total } = prices(programme(EVERYTHING, []), experiments);
    this.list = make(
      "ol",
      { tabindex: "0", "aria-label": title, style: `--rows: ${Math.ceil(items.length / 2)}` },
      ...items.map(({ name, cost }) => make("li", {}, make("span", {}, name), make("b", {}, cost))),
    );
    const sum = make("p", {}, total);
    this.box.append(make("h2", {}, title), this.list, sum);
    this.marks = parts(timeline).map(({ span, part }) => ({
      span,
      marked: part === "total" ? [sum] : [...this.list.children].slice(0, part.first),
    }));
    for (const kind of ["pointerdown", "wheel", "keydown"]) {
      this.list.addEventListener(kind, () => (this.held = true), { passive: true });
    }
  }

  /** Shows it if it is mentioned at the moment `t`. Where it does not fit, it moves along with the voice. */
  update(t: number, touring: boolean): void {
    const [from, to] = this.times;
    const shown = touring && t >= from && t < to;
    if (this.box.hidden === shown) this.box.hidden = !shown;
    for (const { span, marked } of this.marks) {
      const told = t >= span[0] && t < span[1];
      for (const line of marked) line.classList.toggle("told", told);
    }
    if (!shown) this.held = false;
    if (!shown || this.held) return;
    // Not before the narrator is done with the lines at the top.
    const begins = this.marks[0]!.span[1];
    const share = clamp((t - begins) / (to - 2.5 - begins), 0, 1);
    this.list.scrollTop = share * (this.list.scrollHeight - this.list.clientHeight);
  }
}
