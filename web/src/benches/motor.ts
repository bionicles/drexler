// A small electric motor whose plates nearly touch: how hard it pushes, and when it sparks.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { average, bestSetting, strained, supply, threshold, thrust, type Gap } from "./sparking";

/** Teeth side by side in the picture. */
const TEETH = 7;
const FIXED = 0.25;

export function motor({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "motors")!.limit as { AtLeast: number };
  let gap: Gap = { volts: 5, wide: 50e-9, sharp: 30 };
  let [moved, before] = [0, 0];

  const picture = moving("The teeth of a motor slide past each other, until a spark jumps between them", 0.5, (paper, seconds) => {
    // Illustrate one constant-speed pitch. The voltage cuts out at alignment.
    const runs = strained(gap) < 1;
    if (runs) moved = (moved + (seconds - before) * 0.4) % 1;
    before = seconds;
    const instant = thrust(gap, (FIXED - moved + 1) % 1);
    teeth(paper, gap, moved, instant > 0, runs ? undefined : seconds);
    const { pen, colour } = paper;
    pen.fillStyle = colour("ink");
    pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
    pen.fillText(!runs ? "Spark at the marked tooth · drive off" : instant > 0 ? `On · ${quantity(instant, "Pa")}` : "Off · coasting", 12, 18);
  });
  const [push, field, sparks, most] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const runs = strained(gap) < 1;
    write(push, runs ? quantity(average(gap), "Pa") : "0 Pa · drive off");
    const fieldMV = gap.volts / gap.wide / 1e6;
    write(field, `${rounded(fieldMV)} MV/m across the gap, ${rounded(fieldMV * gap.sharp)} MV/m at the tip`);
    write(sparks, `${runs ? "Below" : "At or above"} the assumed limit of ${rounded(threshold(gap))} V`);
    const volts = bestSetting(gap);
    const best = average({ ...gap, volts });
    write(most, `${quantity(best, "Pa")} at ${volts} V. The single motor test asks for ${quantity(limit.AtLeast, "Pa")}.`);
  };
  const box = bench(
    "Computed",
    "Power the teeth as they approach. Switch off as they pass, or the pull back cancels the push. The picture runs at a steady speed. The spark limit comes from copper in wider gaps. Applying it to these teeth is a guess.",
    picture,
    make(
      "div.mixer.named",
      {},
      slider("Voltage", { ...supply, value: gap.volts }, (value) => `${rounded((gap = { ...gap, volts: value }).volts)} V`, () => renew()),
      slider("Gap between teeth", { least: 20, most: 500, step: 5, value: gap.wide * 1e9 }, (value) => length((gap = { ...gap, wide: value / 1e9 }).wide), () => renew()),
      slider("Peak field relative to the average", { least: 3, most: 150, step: 1, value: gap.sharp }, (value) => `${count((gap = { ...gap, sharp: value }).sharp)} times`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Mean driving pressure over one tooth spacing"), push),
      make("div", {}, make("dt", {}, "Field while on"), field),
      make("div", {}, make("dt", {}, "How close to a spark?"), sparks),
      make("div", {}, make("dt", {}, "Highest mean pressure on this supply"), most),
    ),
  );
  renew();
  return box;
}

/** Two rows of teeth. The upper one has moved by a share of a tooth. After a spark, `sparks` says when it is. */
function teeth({ pen, width, height, colour }: Paper, { sharp }: Gap, moved: number, powered: boolean, sparks: number | undefined): void {
  // Magnification follows the gap so the shape matches the field calculation.
  const pitch = Math.min(width / TEETH, height * 0.84);
  const [tooth, tall, middle] = [0.5 * pitch, (3 * pitch) / 8, 0.5 * height];
  const half = pitch / 16;
  pen.lineWidth = 1.5;
  pen.strokeStyle = colour("outline");
  const row = (side: 1 | -1, shift: number, name: "teal" | "mustard") => {
    const face = middle - side * half;
    pen.beginPath();
    pen.moveTo(-pitch, face - side * 2 * tall);
    for (let n = -1; n <= Math.ceil(width / pitch); n++) {
      const x = (n + shift) * pitch;
      pen.lineTo(x, face - side * tall);
      pen.lineTo(x, face);
      pen.lineTo(x + tooth, face);
      pen.lineTo(x + tooth, face - side * tall);
    }
    pen.lineTo(width + pitch, face - side * tall);
    pen.lineTo(width + pitch, face - side * 2 * tall);
    pen.closePath();
    pen.fillStyle = colour(name);
    pen.fill();
    pen.stroke();
  };
  pen.globalAlpha = powered || sparks !== undefined ? 1 : 0.4;
  row(1, moved, "teal");
  pen.globalAlpha = 1;
  row(-1, FIXED, "mustard");
  // The sharpest spot: the narrower it is, the more it strengthens the field.
  const [x, y] = [(Math.floor(width / (2 * pitch)) + FIXED) * pitch + 0.5 * tooth, middle + half];
  const [high, thin] = [Math.min(0.6 * half, 9), 1.5 + 60 / sharp];
  pen.beginPath();
  pen.moveTo(x - thin, y);
  pen.lineTo(x, y - high);
  pen.lineTo(x + thin, y);
  pen.fillStyle = colour("mustard");
  pen.fill();
  pen.stroke();
  if (sparks === undefined) return;
  // It flickers a few times a second.
  const flash = Math.floor(sparks * 6);
  pen.strokeStyle = colour("coral");
  pen.lineWidth = 2;
  pen.beginPath();
  pen.arc(x, middle, half + 12, 0, 2 * Math.PI);
  pen.stroke();
  pen.lineWidth = 4;
  pen.lineJoin = "round";
  pen.beginPath();
  const steps = 6;
  for (let n = 0; n <= steps; n++) {
    const aside = n % steps ? 11 * Math.sin(12.9898 * (n + 7 * flash)) : 0;
    pen.lineTo(x + aside, y - high - ((2 * half - high) * n) / steps);
  }
  pen.stroke();
}
