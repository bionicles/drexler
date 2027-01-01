// Twenty small sliders side by side on a turntable, until they fail: how far do faces of diamond and graphite slide?

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, duration, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { fails, heats } from "./wearing";

const SLIDERS = 20;
/** The whole run takes so long in the picture, s, and ends where nearly all have failed. */
const SHOWS = 12;
const RESTS = 2;
const ENDS = 2;

const kilometres = (metres: number) => `${count(metres / 1e3)} km`;

export function sliders({ questions }: Facts): HTMLElement {
  const limits = ["wear", "friction"].map((name) => questions.find(({ id }) => id === name)!.limit) as [{ AtLeast: number }, { AtMost: number }];
  let half = 1e6;
  let speed = 5;
  let resists = 5e4;
  let ends = draw();
  let begun = 0;

  /** How far each one will get, as a share of the usual distance. */
  function draw(): number[] {
    return Array.from({ length: SLIDERS }, () => fails(1, Math.random()));
  }
  const picture = moving("A turntable from above, with twenty sliders on it. Those that have failed are red", 0.72, (paper, seconds) => {
    if (seconds - begun > SHOWS + RESTS) [ends, begun] = [draw(), seconds];
    const gone = seconds ? ENDS * Math.min(1, (seconds - begun) / SHOWS) : 0.8;
    table(paper, ends, gone, seconds);
    write(says, `After ${kilometres(gone * half)}, ${ends.filter((end) => end > gone).length} of ${SLIDERS} still slide.`);
  });
  const says = make("small", {}, "");
  const [first, long, heat, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const worst = fails(half, 1 / SLIDERS);
    write(first, kilometres(worst));
    write(long, duration((ENDS * half) / speed));
    write(heat, `${rounded(heats(resists, speed) / 1e6)} MW/m²`);
    const far = half / 1e3 >= limits[0].AtLeast;
    const smooth = resists <= limits[1].AtMost;
    write(enough, far && smooth ? "Yes" : `No: ${[far ? "" : `half have to get ${count(limits[0].AtLeast)} km`, smooth ? "" : `they may resist with ${quantity(limits[1].AtMost, "Pa")} at most`].filter(Boolean).join(", and ")}`);
  };
  const box = bench(
    "Rehearsed",
    "We assume similar sliders wear out at different times. The test would measure their lifetimes and friction.",
    picture,
    says,
    make("small", {}, "Working sliders touch the wheel. Failed sliders move outside the rim. Spokes show rotation."),
    make(
      "div.mixer.named",
      {},
      slider("Median distance to failure", { least: 3, most: 8, step: 0.05, value: Math.log10(half) }, (value) => kilometres((half = 10 ** value)), () => renew()),
      slider("Sliding speed", { least: 0.5, most: 10, step: 0.5, value: speed }, (value) => `${(speed = value)} m/s`, () => renew()),
      slider("Frictional stress", { least: 3.5, most: 7.5, step: 0.05, value: Math.log10(resists) }, (value) => quantity((resists = 10 ** value), "Pa"), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Distance by which one in twenty fails"), first),
      make("div", {}, make("dt", {}, "Time to twice the median distance"), long),
      make("div", {}, make("dt", {}, "Heat per unit area"), heat),
      make("div", {}, make("dt", {}, "Would that do for the factory?"), enough),
    ),
  );
  renew();
  return box;
}

/** The turntable turns below, and the sliders hang on arms from outside. */
function table({ pen, width, height, colour }: Paper, ends: number[], gone: number, seconds: number): void {
  const [x, y, radius] = [0.5 * width, 0.5 * height, 0.4 * height];
  const disc = (far: number, fill: string) => {
    pen.beginPath();
    pen.arc(x, y, far, 0, 2 * Math.PI);
    pen.fillStyle = fill;
    pen.fill();
    pen.stroke();
  };
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  disc(radius, colour("line"));
  // Marks on the table show how it turns.
  pen.strokeStyle = colour("quiet");
  pen.globalAlpha = 0.6;
  for (let n = 0; n < 12; n++) {
    const turn = 1.2 * seconds + (n / 12) * 2 * Math.PI;
    pen.beginPath();
    pen.moveTo(x + 0.25 * radius * Math.cos(turn), y + 0.25 * radius * Math.sin(turn));
    pen.lineTo(x + 0.62 * radius * Math.cos(turn), y + 0.62 * radius * Math.sin(turn));
    pen.stroke();
  }
  pen.globalAlpha = 1;
  ends.forEach((end, n) => {
    const angle = (n / ends.length) * 2 * Math.PI;
    const [cos, sin] = [Math.cos(angle), Math.sin(angle)];
    const lasts = end > gone;
    // Whoever has failed is lifted off, away from the table.
    const far = (lasts ? 0.8 : 1.04) * radius;
    pen.strokeStyle = colour("quiet");
    pen.lineWidth = 2;
    pen.beginPath();
    pen.moveTo(x + far * cos, y + far * sin);
    pen.lineTo(x + 1.2 * radius * cos, y + 1.2 * radius * sin);
    pen.stroke();
    pen.strokeStyle = colour("outline");
    pen.lineWidth = 1;
    pen.beginPath();
    pen.arc(x + far * cos, y + far * sin, 0.065 * radius, 0, 2 * Math.PI);
    pen.fillStyle = colour(lasts ? "teal" : "coral");
    pen.fill();
    pen.stroke();
  });
  pen.strokeStyle = colour("outline");
  disc(0.08 * radius, colour("mustard"));
}
