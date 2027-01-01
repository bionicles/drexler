// A day on which something breaks, as a curve: how many cars' worth of blocks the shelves hold.

import { make, write } from "../dom";
import type { Day } from "../engine";
import { clamp } from "../ease";
import { rounded } from "../format";
import { BREAKS, clock, story } from "../verdict";

const HOURS = 24;

export class DayCurve {
  readonly box: HTMLElement;
  private readonly plot = make("div.plot", { tabindex: "0", role: "slider", "aria-label": "Time of day", "aria-valuemin": "0", "aria-valuemax": String(HOURS) });
  private readonly top = make("span", {});
  private readonly told = make("p.aside", { "aria-live": "polite" });
  private readonly reading = make("output", {});
  private day: Day | null = null;
  /** Where the pointer is: noon at first, when most breakdowns are still felt. */
  private hour = HOURS / 2;

  constructor() {
    const ticks = [0, 6, 12, 18, HOURS].map((hour) => make("span", { style: `--at: ${hour / HOURS}` }, clock(hour)));
    this.box = make(
      "div.day",
      {},
      make("p.measure", {}, "This fault test counts stock by mass. A missing part can stop assembly sooner. Shading marks the repair. The line marks your selected time."),
      make("div.scale", {}, this.top, make("span", {}, "0")),
      this.plot,
      make("div.hours", { "aria-hidden": "true" }, ...ticks),
      this.reading,
      this.told,
    );
    const point = (event: PointerEvent) => {
      const { left, width } = this.plot.getBoundingClientRect();
      this.look(((event.clientX - left) / width) * HOURS);
    };
    this.plot.addEventListener("pointermove", point);
    this.plot.addEventListener("pointerdown", point);
    this.plot.addEventListener("keydown", (event) => {
      const step = { ArrowLeft: -0.25, ArrowRight: 0.25, Home: -HOURS, End: HOURS }[event.key];
      if (step === undefined) return;
      event.preventDefault();
      event.stopPropagation();
      this.look(this.hour + step);
    });
  }

  /** Draws a day that something broke on until it was repaired some hours later, or nothing. */
  show(day: Day | null, repair: number): void {
    this.day = day;
    this.box.hidden = !day;
    if (!day) return;
    const most = Math.max(...day.shelves, 1e-9);
    const points = day.shelves.map((cars, n) => `${((HOURS * n) / (day.shelves.length - 1)).toFixed(2)},${(1 - cars / most).toFixed(4)}`).join(" ");
    this.plot.innerHTML = `<svg viewBox="0 0 ${HOURS} 1" preserveAspectRatio="none" aria-hidden="true">
      <rect class="broken" x="${BREAKS}" y="0" width="${repair}" height="1"/><line x1="${BREAKS + repair}" x2="${BREAKS + repair}" y2="1" stroke="currentColor" stroke-dasharray="4 3"/>
      <polygon points="0,1 ${points} ${HOURS},1"/><polyline points="${points}"/></svg>
      <i></i>`;
    write(this.top, rounded(most));
    write(this.told, `Repair ends at ${clock(BREAKS + repair)} (dashed line). ${story(day)}`);
    this.look(this.hour);
  }

  /** Reads the curve at a time of day. */
  private look(hour: number): void {
    if (!this.day) return;
    const n = Math.round((clamp(hour, 0, HOURS) / HOURS) * (this.day.shelves.length - 1));
    this.hour = (HOURS * n) / (this.day.shelves.length - 1);
    const text = `At ${clock(this.hour)} the blocks on the shelves weigh as much as ${rounded(this.day.shelves[n]!, 3)} cars. Output so far is ${rounded(this.day.cars[n]!, 3)} cars.`;
    write(this.reading, text);
    this.plot.setAttribute("aria-valuenow", String(this.hour));
    this.plot.setAttribute("aria-valuetext", text);
    this.plot.style.setProperty("--at", `${(100 * this.hour) / HOURS}%`);
  }
}
