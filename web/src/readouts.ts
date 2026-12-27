// The small label on the picture: what we see, how big it is, how fast it runs.

import { find, make, write } from "./dom";
import type { Facts, Status } from "./engine";
import { capital, count, pace, rate, scaleBar } from "./format";

/** Longest the scale bar may be, CSS px. */
const BAR = 80;

export class Readouts {
  private readonly place = find("#place");
  private readonly bar = find("#bar");
  private readonly size = find("#size");
  private readonly rate = find("#rate");
  private readonly parallel = find("#parallel");
  private readonly pace = find("#pace");
  private readonly legend = find("#legend");
  private legendShown = "";

  constructor(private readonly paints: Facts["paints"]) {}

  /** `width` is the width of the picture, CSS px, and `speed` how many times faster than usual the viewer watches. */
  update(status: Status, width: number, speed: number): void {
    const { pixels, label } = scaleBar(status.view_width / width, BAR);
    this.bar.style.width = `${pixels.toFixed(1)}px`;
    write(this.size, label);
    write(this.place, status.place);
    write(this.rate, status.hertz ? capital(rate(status.hertz)) : "");
    write(this.parallel, chambers(status.parallel));
    write(this.pace, capital(pace(status.clock * speed)));
    this.explain(status.legend);
  }

  private explain(legend: Status["legend"]): void {
    const key = JSON.stringify(legend);
    if (key === this.legendShown) return;
    this.legendShown = key;
    this.legend.replaceChildren(
      ...legend.map(([paint, meaning]) => {
        const swatch = make("i", {});
        const { light, dark } = this.paints.find(({ name }) => name === paint)!;
        swatch.style.background = `light-dark(${light}, ${dark})`;
        return make("li", {}, swatch, capital(meaning));
      }),
    );
  }
}

function chambers(parallel: number | null): string {
  if (!parallel || parallel < 1.5) return "";
  return `${count(parallel)} chambers at once`;
}
