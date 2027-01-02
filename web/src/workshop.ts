// Free play: choose a product, look closer, and build it or separate its service parts.

import { find, make, write } from "./dom";
import { settle } from "./ease";
import { DESIGN, type Design, type Engine, type Facts, type Product, type Status } from "./engine";
import { length } from "./format";
import type { Slide } from "./gestures";
import { BoxMap, type Way } from "./map";
import { PlanSheet } from "./sheets/plan";
import type { Sheet } from "./sheets/sheet";

/** How long the machines take to stop, start or turn round, s. */
const TURNAROUND = 0.25;
/** How quickly the magnification follows the slider, s. */
const APPROACH = 0.25;
/** Machines at rest still creep this fast, so that the engine knows which way they were going. */
const CREEP = 1e-6;

export class Workshop {
  running = true;
  /** Position in `facts.styles`. */
  private style = 0;
  private product = 0;
  /** True until the bench has been cleared for the product. */
  private fresh = true;
  private design: Design = DESIGN.arms;
  private direction = 1;
  /** Present speed: 1 builds, -1 opens the service view. */
  private speed = 1;
  private elapsed = 0;
  private magnification = 0;
  private readonly planSheet: PlanSheet;
  private readonly zoom = find<HTMLInputElement>("#zoom");
  private readonly chamber = find("#chamber");
  private readonly run = find("#run");
  private readonly map = new BoxMap((way) => this.go(way));
  private engine: Engine | undefined;

  constructor(
    facts: Facts,
    private readonly choices: Product[],
    sheet: Sheet,
    /** Brings the view back to the middle, after the scene has moved so far under it. */
    private readonly recentre: (from?: Slide) => void,
  ) {
    this.planSheet = new PlanSheet(sheet, facts.materials, choices);
    const products = find("#products");
    products.append(
      ...choices.map(({ name }, index) => {
        const input = make("input", { type: "radio", name: "product", value: String(index) });
        return make("label", {}, input, make("span", {}, name));
      }),
    );
    products.addEventListener("change", (event) => this.choose(Number((event.target as HTMLInputElement).value)));
    find<HTMLInputElement>("input", products).checked = true;

    const styles = find<HTMLSelectElement>("#style");
    styles.append(...facts.styles.map(({ name }, index) => make("option", { value: String(index) }, name)));
    styles.addEventListener("change", () => (this.style = styles.selectedIndex));

    find("#design").addEventListener("change", (event) => {
      this.design = Number((event.target as HTMLInputElement).value) as Design;
      this.controls();
      this.planSheet.build(this.design);
      this.describeZoom();
      this.recentre();
    });
    find("#direction").addEventListener("change", (event) => {
      this.direction = Number((event.target as HTMLInputElement).value);
      this.controls();
      this.magnification = 0;
      this.speed = this.direction;
      this.elapsed = 0;
      this.fresh = true;
      this.describeZoom();
      this.recentre();
      if (!this.running) this.toggle();
    });
    this.zoom.addEventListener("input", () => this.describeZoom());
    this.run.addEventListener("click", () => this.toggle());
    find("#open-plan").addEventListener("click", () => sheet.toggle());
    this.choose(0);
    this.showRunning();
  }

  /** Takes on an engine, or does without for a while. What the viewer chooses meanwhile is shown when there is one again. */
  use(engine: Engine | undefined): void {
    this.fresh = true;
    this.engine = engine;
    this.planSheet.use(engine);
    this.describeZoom();
  }

  /** Moves on by `dt` seconds. Returns all that the picture depends on. */
  tick(dt: number): number[] {
    const speed = this.direction * (this.running ? 1 : CREEP);
    this.speed += (speed - this.speed) * settle(dt, TURNAROUND);
    const wanted = this.zoom.disabled ? 0 : this.zoom.valueAsNumber;
    this.magnification += (wanted - this.magnification) * settle(dt, APPROACH);
    return [this.product, this.design, this.style, this.speed, this.magnification];
  }

  /** Goes into the box that is seen at a place of the picture, given as shares of its width and height, if there is one. */
  leap(x: number, y: number): boolean {
    const way = this.engine?.app.way_to(x, y);
    if (way) this.go([...way]);
    return !!way;
  }

  /** Goes to the chamber that these lead to. */
  private go(way: Way): void {
    if (!this.engine || this.zoom.disabled) return;
    const moved = this.engine.app.take_way(Uint8Array.from(way));
    this.zoom.value = String(way.length);
    this.describeZoom();
    this.recentre([...moved] as unknown as Slide);
  }

  /** Draws that. Atoms jiggle by the clock `now`, s. */
  draw(engine: Engine, dt: number, now: number): Status {
    if (this.fresh) engine.app.restart_workshop();
    this.fresh = false;
    const depth = this.zoom.disabled ? 0 : Math.round(this.zoom.valueAsNumber);
    const status = engine.workshop(this.product, this.design, this.speed * dt, this.magnification, this.style, now);
    if (this.direction < 0) {
      this.elapsed -= this.speed * dt;
      if (this.running && this.elapsed >= 8) this.toggle();
      return status;
    }
    this.map.update([...engine.app.way(depth)], this.choices[this.product]!.stages, status.idle);
    return status;
  }

  /** What is shown, for whoever wants to see the same. */
  get whereabouts(): Record<string, string | number> {
    const depth = this.zoom.disabled ? 0 : Math.round(this.zoom.valueAsNumber);
    const way = [...(this.engine?.app.way(depth) ?? [])].join("");
    return { play: this.choices[this.product]!.id, design: this.design, operation: this.direction < 0 ? "service" : "build", way: way || "top", zoom: this.magnification };
  }

  toggle(): void {
    if (!this.running && this.elapsed >= 8) {
      this.elapsed = 0;
      this.fresh = true;
    }
    this.running = !this.running;
    this.showRunning();
  }

  private choose(index: number): void {
    this.product = index;
    this.elapsed = 0;
    if (this.direction < 0 && !this.running) this.toggle();
    this.fresh = true;
    this.planSheet.choose(index);
    this.zoom.max = String(this.choices[index]!.stages - 1);
    this.zoom.value = "0";
    this.describeZoom();
    this.recentre();
  }

  private controls(): void {
    this.zoom.disabled = this.direction < 0 || this.design === DESIGN.both;
    if (this.zoom.disabled) find("#map").hidden = true;
    find<HTMLButtonElement>("#open-map").disabled = this.zoom.disabled;
    find<HTMLFieldSetElement>("#design").disabled = this.direction < 0;
  }

  private describeZoom(): void {
    const stage = this.planSheet.plan?.stages[this.zoom.disabled ? 0 : Math.round(this.zoom.valueAsNumber)];
    if (!stage) return;
    const text = this.direction < 0 ? "Body stays whole" : this.zoom.disabled ? "Fixed in Compare" : `Chamber · ${length(stage.chamber[0])}`;
    write(this.chamber, text);
    this.zoom.setAttribute("aria-valuetext", text);
  }

  private showRunning(): void {
    this.run.setAttribute("aria-label", this.running ? "Pause" : "Run");
    find("use", this.run).setAttribute("href", this.running ? "#i-pause" : "#i-play");
  }
}
