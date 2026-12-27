// The canvas: its size in pixels, and how much of it the controls cover.

import { clamp, settle } from "./ease";
import type { Engine } from "./engine";
import { Quality } from "./quality";

/** More pixels per CSS pixel than this cannot be seen. */
const DENSEST = 3;
/** The picture keeps at least this share of the height, however tall the controls are. */
const LEAST = 0.34;

/** How to draw, as the engine takes it: canvas size and density, shares covered above and below, and the scale inside. */
type Shape = [width: number, height: number, density: number, above: number, below: number, scale: number];

export class Stage {
  readonly quality = new Quality();
  /** Width of the picture, CSS px. */
  width = 1;
  private height = 1;
  /** Shares of the height that are covered above and below, or nothing before the first frame. */
  private goal: [number, number] | undefined;
  /** The same as the picture takes it: it follows gently. */
  private covered: [number, number] | undefined;
  private shape!: Shape;

  /** `label` lies on the top of the picture; `panels` may cover the bottom. `reshaped` hears when any of them changes. */
  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly label: HTMLElement,
    private readonly panels: HTMLElement[],
    reshaped: () => void,
  ) {
    const watch = new ResizeObserver(() => {
      this.measure();
      reshaped();
    });
    for (const element of [canvas, label, ...panels]) watch.observe(element);
    this.measure();
  }

  private measure(): void {
    this.width = Math.max(1, this.canvas.clientWidth);
    this.height = Math.max(1, this.canvas.clientHeight);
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

  /** Moves on by `dt` seconds. Reads the page only if something on it may be moving. Returns all that the picture depends on. */
  tick(dt: number, moving: boolean): number[] {
    if (moving || !this.goal) this.goal = this.cover();
    const { goal, covered = goal, quality } = this;
    const pace = settle(dt, 0.18);
    this.covered = [covered[0] + (goal[0] - covered[0]) * pace, covered[1] + (goal[1] - covered[1]) * pace];
    const density = Math.min(devicePixelRatio, DENSEST);
    const [width, height] = [Math.round(this.width * density), Math.round(this.height * density)];
    quality.fit(width, height, density);
    this.shape = [width, height, density, ...this.covered, quality.scale];
    return [...this.shape, quality.fineness];
  }

  /** Gets the canvas and the engine ready to draw like that. */
  set(engine: Engine): void {
    const [width, height] = this.shape;
    // Setting a canvas size clears it, even to the same size.
    if (this.canvas.width !== width) this.canvas.width = width;
    if (this.canvas.height !== height) this.canvas.height = height;
    engine.app.resize(...this.shape);
    engine.app.set_fineness(this.quality.fineness);
  }
}
