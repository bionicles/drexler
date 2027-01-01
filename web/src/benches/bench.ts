// Test benches: a small simulation of an experiment, to try before anybody pays for the real one.

import { calm } from "../calm";
import { make, write } from "../dom";

/** How far to trust what a bench shows. */
export type Standing = "Computed" | "Rehearsed";

const STANDINGS: Record<Standing, string> = {
  Computed: "Simulation.",
  Rehearsed: "Hypothetical experiment. Results depend on your assumptions.",
};

/** What there is to draw with: the size of the picture in CSS pixels, and the page's colours. */
export interface Paper {
  pen: CanvasRenderingContext2D;
  width: number;
  height: number;
  colour(name: "paper" | "ink" | "outline" | "quiet" | "line" | "teal" | "coral" | "mustard"): string;
}

/** A picture that is drawn anew for as long as it can be seen. `draw` gets the seconds that it has been seen for. */
export function moving(label: string, tall: number, draw: (paper: Paper, seconds: number) => void): HTMLCanvasElement {
  const canvas = make("canvas", { role: "img", "aria-label": label }) as HTMLCanvasElement;
  canvas.style.aspectRatio = `${1 / tall}`;
  const pen = canvas.getContext("2d")!;
  let [seconds, before, request] = [0, 0, 0];
  const next = (now: number) => {
    // A page that was away does not have to catch up, and the first picture may carry a time before the start.
    seconds += Math.min(Math.max(now - before, 0), 100) / 1000;
    before = now;
    request = requestAnimationFrame(next);
    const { clientWidth: width, clientHeight: height } = canvas;
    if (!width) return;
    const fine = Math.min(devicePixelRatio, 2);
    const size = [width, height].map((side) => Math.round(side * fine)) as [number, number];
    if (canvas.width !== size[0] || canvas.height !== size[1]) [canvas.width, canvas.height] = size;
    const style = getComputedStyle(canvas);
    pen.setTransform(fine, 0, 0, fine, 0, 0);
    pen.clearRect(0, 0, width, height);
    const colour: Paper["colour"] = (name) => style.getPropertyValue(`--${name}`);
    draw({ pen, width, height, colour }, calm.matches ? 0 : seconds);
  };
  new IntersectionObserver((entries) => {
    cancelAnimationFrame(request);
    if (!entries.at(-1)!.isIntersecting) return;
    before = performance.now();
    request = requestAnimationFrame(next);
  }).observe(canvas);
  return canvas;
}

/** Name both axes and keep the key next to the plot, even on narrow screens. */
export function plot(canvas: HTMLCanvasElement, vertical: string, horizontal: string, key: string, direction: "↑" | "↓" = "↑"): HTMLElement {
  return make("figure.plot-key", {}, make("small", {}, `${direction} ${vertical} · → ${horizontal}`), canvas, make("figcaption", {}, make("small", {}, key)));
}

/** A choice between a few things, side by side. */
export function choice(name: string, options: string[], chosen: (index: number) => void): HTMLElement {
  const group = `bench-${name.toLowerCase().replaceAll(/\W+/g, "-")}`;
  const field = make(
    "fieldset.switch",
    {},
    make("legend", {}, name),
    ...options.map((option, index) => {
      const input = make("input", { type: "radio", name: group, value: String(index) }) as HTMLInputElement;
      input.checked = index === 0;
      input.addEventListener("change", () => chosen(index));
      return make("label", {}, input, make("span", {}, option));
    }),
  );
  return field;
}

/** A slider with its name above it. `chosen` takes the value and says it in words, and `then` follows every change. */
export function slider(
  name: string,
  { least, most, step, value }: { least: number; most: number; step: number; value: number },
  chosen: (value: number) => string,
  then: () => void,
): HTMLElement {
  const range = { type: "range", min: `${least}`, max: `${most}`, step: `${step}`, value: `${value}` };
  const input = make("input", { ...range, "aria-label": name }) as HTMLInputElement;
  const said = make("output", {});
  const tell = () => {
    const text = chosen(Number(input.value));
    write(said, text);
    input.setAttribute("aria-valuetext", text);
  };
  input.addEventListener("input", () => {
    tell();
    then();
  });
  tell();
  return make("label", {}, make("span", {}, name), input, said);
}

/** A button that sets up something large in its own place. What it needs is only fetched then. */
export function offer(name: string, build: () => Promise<HTMLElement>): HTMLElement {
  const button = make("button.plain", { type: "button" }, name) as HTMLButtonElement;
  button.addEventListener("click", async () => {
    button.disabled = true;
    try {
      button.replaceWith(await build());
    } catch {
      write(button, "It did not arrive. Try again");
      button.disabled = false;
    }
  });
  return make("div", {}, button);
}

/** The whole bench: what there is to see, how far to trust it, and what only the experiment itself can tell. */
export function bench(standing: Standing, open: string, ...parts: HTMLElement[]): HTMLElement {
  return make(
    "div.trial",
    {},
    ...parts,
    make("p", {}, make("small", {}, make("b", {}, STANDINGS[standing]), ` ${open}`)),
  );
}
