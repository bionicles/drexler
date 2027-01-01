// The small label on the picture: what we see, how big it is, how fast it runs.

import { find, make, write } from "./dom";
import type { Facts, Status } from "./engine";
import type { View } from "./gestures";
import { capital, count, pace, rate, scaleBar, settings } from "./format";
import type { Quality } from "./quality";

/** Number and commit, filled in by the build. */
declare const VERSION: string;

/** Longest the scale bar may be, CSS px. */
const BAR = 80;

export class Readouts {
  private readonly place = find("#place");
  private readonly bar = find("#bar");
  private readonly size = find("#size");
  private readonly rate = find("#rate");
  private readonly parallel = find("#parallel");
  private readonly pace = find("#pace");
  private readonly trace = find("#trace");
  private readonly legend = find("#legend");
  private legendShown = "";

  constructor(private readonly paints: Facts["paints"]) {}

  /** `width` is the width of the picture, CSS px, and `speed` how many times faster than usual the viewer watches. */
  update(status: Status, width: number, speed: number): void {
    const { pixels, label } = scaleBar(status.view_width / width, BAR);
    this.bar.style.width = `${pixels.toFixed(1)}px`;
    write(this.size, label);
    write(this.place, status.place);
    write(this.rate, status.hertz ? `Machine · ${rate(status.hertz)}` : "");
    write(this.parallel, chambers(status.parallel));
    write(this.pace, capital(pace(status.clock * speed)));
    this.explain(status.legend);
  }

  /** Which page this is, where in it, and from where one looks, as the `story` tool takes it: so that a screenshot is enough to
   * draw the same picture again. And how well this device keeps up. */
  locate(where: Record<string, number | string>, view: View, { rate, scale }: Quality): void {
    const [x, y, z] = view.slide;
    const { yaw, pitch, distance } = view;
    write(this.trace, `${VERSION} ${settings({ ...where, yaw, pitch, distance, x, y, z })} size=${window.innerWidth}x${window.innerHeight} scale=${scale} fps=${rate || "?"}`);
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
