// The canvas: its size in pixels, and how much of it the controls cover.

import { clamp, settle } from "./ease";
import type { Engine } from "./engine";
import { Quality } from "./quality";

/** More pixels per CSS pixel than this cannot be seen. */
const DENSEST = 3;
/** The picture keeps at least this share of the height, however tall the controls are. */
const LEAST = 0.34;

export class Stage {
  readonly quality = new Quality();
  /** Width of the picture, CSS px. */
  width = 1;
  private height = 1;
  /** Shares of the height covered above and below, or nothing before the first frame. */
  private covered: [number, number] | undefined;

  /** `label` lies on the top of the picture; `panels` may cover the bottom. */
  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly label: HTMLElement,
    private readonly panels: HTMLElement[],
    private readonly reshaped: () => void,
  ) {
    new ResizeObserver(() => this.measure()).observe(canvas);
    this.measure();
    this.quality.begin(this.width * this.density, this.height * this.density, this.density);
  }

  private get density(): number {
    return Math.min(devicePixelRatio, DENSEST);
  }

  private measure(): void {
    this.width = Math.max(1, this.canvas.clientWidth);
    this.height = Math.max(1, this.canvas.clientHeight);
    this.reshaped();
  }

  /** The shares of the height that are covered by the label above and by panels below. */
  private cover(): [number, number] {
    const { top, bottom, right } = this.canvas.getBoundingClientRect();
    const below = this.panels
      .map((panel) => panel.getBoundingClientRect())
      // Leaves out panels that are not shown, or that stand beside the picture.
      .filter((panel) => panel.width && panel.left < right)
      .reduce((most, panel) => Math.max(most, bottom - panel.top), 0);
    // On wide screens the label only takes a corner.
    const wide = this.width > this.height;
    const above = wide || !this.label.offsetWidth ? 0 : this.label.getBoundingClientRect().bottom - top;
    const shares = [above, below].map((side) => clamp(side / this.height, 0, 1));
    const crowded = Math.max(1, (shares[0]! + shares[1]!) / (1 - LEAST));
    return [shares[0]! / crowded, shares[1]! / crowded];
  }

  /** Tells the engine how to draw this frame. Costs nothing if nothing has changed. */
  tick(engine: Engine, dt: number): void {
    const goal = this.cover();
    const now = this.covered ?? goal;
    const pace = settle(dt, 0.18);
    this.covered = [now[0] + (goal[0] - now[0]) * pace, now[1] + (goal[1] - now[1]) * pace];
    const [width, height] = [this.width, this.height].map((side) => Math.round(side * this.density));
    // Setting a canvas size clears it, even to the same size.
    if (this.canvas.width !== width) this.canvas.width = width!;
    if (this.canvas.height !== height) this.canvas.height = height!;
    engine.app.resize(width!, height!, this.density, ...this.covered, this.quality.scale);
    engine.app.set_fineness(this.quality.fineness);
  }
}
