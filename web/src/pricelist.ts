// The price list on the page, over the picture.

import { find, make } from "./dom";
import { clamp } from "./ease";
import { programme, type Facts } from "./engine";
import { EVERYTHING, mentioned, prices } from "./prices";

/** Shows the list while the narrator talks about it. */
export class PriceList {
  private readonly box = find("#prices");
  private readonly list: HTMLElement;
  private readonly times: [number, number];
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
    this.box.append(make("h2", {}, title), this.list, make("p", {}, total));
    for (const kind of ["pointerdown", "wheel", "keydown"]) {
      this.list.addEventListener(kind, () => (this.held = true), { passive: true });
    }
  }

  /** Shows it if it is mentioned at the moment `t`. Where it does not fit, it moves along with the voice. */
  update(t: number, touring: boolean): void {
    const [from, to] = this.times;
    const shown = touring && t >= from && t < to;
    if (this.box.hidden === shown) this.box.hidden = !shown;
    if (!shown) this.held = false;
    if (!shown || this.held) return;
    const share = clamp((t - from - 2.5) / (to - from - 5), 0, 1);
    this.list.scrollTop = share * (this.list.scrollHeight - this.list.clientHeight);
  }
}
