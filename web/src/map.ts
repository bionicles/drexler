// The map in the workshop: the chamber around the one in view, and the ones behind it, seen from the window. Tap one to go there.

import { find, make, write } from "./dom";

/** Which of the three chambers at the window comes next at every stage, the lowest being 0. */
export type Way = readonly number[];

/** Chambers get a third as large at every stage, and are drawn as wide as they are high here, so that fingers can tell them apart. */
const RATIO = 3;
/** Stages in the picture, from the one around the chamber in view. The boxes of the last are too small to tap. */
const SHOWN = 4;
/** Right edge and size of the outermost chamber on the map, in units of its view box. */
const EDGE = 100;
const SIZE = 67;

interface Box {
  way: Way;
  x: number;
  y: number;
  size: number;
}

/** The chambers on the map if the view has gone this way, the largest first. */
export function boxes(way: Way, stages: number): Box[] {
  const top: Box = { way: way.slice(0, -1), x: EDGE - SIZE, y: 0, size: SIZE };
  const all = [top];
  let outer = [top];
  for (let stage = 1; stage < SHOWN && top.way.length + stage < stages; stage++) {
    outer = outer.flatMap((box) => {
      const size = box.size / RATIO;
      return [0, 1, 2].map((row) => ({ way: [...box.way, row], x: box.x - size, y: box.y + (RATIO - 1 - row) * size, size }));
    });
    all.push(...outer);
  }
  return all;
}

/** How one gets from the outermost chamber to that one, in words. */
export function named(way: Way): string {
  const row = way.at(-1);
  return row === undefined ? "Stage 1" : `Stage ${way.length + 1}, ${["below", "in the middle", "above"][row]}`;
}

export class BoxMap {
  private readonly picture = find("#boxes");
  private readonly depth = find("#depth");
  private readonly hint = find("#hint");
  private readonly inward = find<HTMLButtonElement>("#map-in");
  private readonly out = find<HTMLButtonElement>("#map-out");
  private readonly top = find<HTMLButtonElement>("#map-top");
  private way: Way = [];
  private shown = "";

  /** `go` leads to a chamber. */
  constructor(private readonly go: (way: Way) => void) {
    this.inward.addEventListener("click", () => this.go([...this.way, 1]));
    this.out.addEventListener("click", () => this.go(this.way.slice(0, -1)));
    this.top.addEventListener("click", () => this.go([]));
  }

  /** The view is on the way to the last of these chambers, in a factory with so many stages. It may never have anything to do. */
  update(way: Way, stages: number, idle: boolean): void {
    const key = `${way.join("")} ${stages} ${idle}`;
    if (key === this.shown) return;
    this.way = way;
    write(this.depth, `Stage ${way.length + 1} of ${stages}`);
    this.inward.disabled = way.length + 1 >= stages;
    write(this.hint, idle ? "This part of the product is hollow." : "The dot marks this room. Tap a numbered room or double-tap the picture.");
    this.out.disabled = this.top.disabled = way.length === 0;
    const had = this.picture.contains(document.activeElement);
    this.shown = key;
    this.picture.replaceChildren(
      ...boxes(way, stages).map((box) => {
        const depth = box.way.length;
        const tiny = depth > Math.max(0, way.length - 1) + 1;
        const element = tiny ? make("i", {}) : make("button", { type: "button", "aria-label": named(box.way) }, String(depth + 1));
        if (box.way.join() === way.join()) element.setAttribute("aria-current", "location");
        for (const [side, value] of [["left", box.x], ["top", (box.y / SIZE) * 100], ["width", box.size], ["height", (box.size / SIZE) * 100]] as const) {
          element.style.setProperty(side, `${value.toFixed(3)}%`);
        }
        if (!tiny) element.addEventListener("click", () => {
          this.go(box.way);
          if (window.innerWidth < 700) {
            find("#map").hidden = true;
            find("#open-map").focus();
          }
        });
        return element;
      }),
    );
    if (had) find<HTMLButtonElement>("[aria-current]", this.picture).focus({ preventScroll: true });
  }
}
