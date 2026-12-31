// A small electric motor whose plates nearly touch: how hard it pushes, and when it sparks.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { hardest, pulls, strained, type Gap } from "./sparking";

/** Teeth side by side in the picture. */
const TEETH = 7;

export function motor({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "motors")!.limit as { AtLeast: number };
  let gap: Gap = { volts: 5, wide: 50e-9, sharp: 30 };
  let [moved, before] = [0, 0];

  const picture = moving("The teeth of a motor slide past each other, until a spark jumps between them", 0.5, (paper, seconds) => {
    // The harder it pushes, the faster it runs. A spark ends that.
    const runs = strained(gap) < 1;
    if (runs) moved += (seconds - before) * 0.25 * Math.sqrt(pulls(gap) / limit.AtLeast);
    before = seconds;
    teeth(paper, gap, moved % 1, runs ? undefined : seconds);
  });
  const [push, field, sparks, most] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const runs = strained(gap) < 1;
    write(push, runs ? quantity(pulls(gap), "Pa") : "Nothing any more");
    write(field, `${rounded(gap.volts / gap.wide / 1e6)} million volts per metre`);
    write(sparks, runs ? `No. It would at ${rounded(gap.volts / strained(gap))} volts` : "Yes. It is broken");
    const best = hardest(gap.sharp);
    write(most, `${quantity(best, "Pa")}. ${best >= limit.AtLeast ? "That would do" : "Too little"}: it takes ${quantity(limit.AtLeast, "Pa")}`);
  };
  const box = bench(
    "Rehearsed",
    "How smooth the metal in such small gaps is, and whether it sparks at the same field there, is what the experiment would find out. Here you choose it.",
    picture,
    make(
      "div.mixer.named",
      {},
      slider("Voltage", { least: 0.5, most: 60, step: 0.5, value: gap.volts }, (value) => `${rounded((gap = { ...gap, volts: value }).volts)} V`, () => renew()),
      slider("The gap is as wide as", { least: 20, most: 500, step: 5, value: gap.wide * 1e9 }, (value) => length((gap = { ...gap, wide: value / 1e9 }).wide), () => renew()),
      slider("At its sharpest spot, the field is stronger by", { least: 3, most: 150, step: 1, value: gap.sharp }, (value) => `${count((gap = { ...gap, sharp: value }).sharp)} times`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Each square metre of it pushes with"), push),
      make("div", {}, make("dt", {}, "The field between the teeth"), field),
      make("div", {}, make("dt", {}, "Does it spark?"), sparks),
      make("div", {}, make("dt", {}, "The most that such metal bears"), most),
    ),
  );
  renew();
  return box;
}

/** Two rows of teeth. The upper one has moved by a share of a tooth. After a spark, `sparks` says when it is. */
function teeth({ pen, width, height, colour }: Paper, { wide, sharp }: Gap, moved: number, sparks: number | undefined): void {
  const pitch = width / TEETH;
  const [tooth, tall, middle] = [0.5 * pitch, 0.2 * height, 0.5 * height];
  // Gaps of 20 to 500 nanometres, drawn so that one can tell them apart.
  const half = 0.5 * height * (0.03 + 0.05 * Math.log2(wide / 20e-9));
  pen.lineWidth = 1.5;
  pen.strokeStyle = colour("outline");
  const row = (side: 1 | -1, shift: number, name: "teal" | "mustard") => {
    const face = middle - side * half;
    pen.beginPath();
    pen.moveTo(-pitch, face - side * 2 * tall);
    for (let n = -1; n <= TEETH; n++) {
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
  row(1, moved, "teal");
  row(-1, 0.25, "mustard");
  // The sharpest spot: the narrower it is, the more it strengthens the field.
  const [x, y] = [(Math.floor(TEETH / 2) + 0.25) * pitch + 0.5 * tooth, middle + half];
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
  pen.lineWidth = 2.5;
  pen.lineJoin = "round";
  pen.beginPath();
  const steps = 6;
  for (let n = 0; n <= steps; n++) {
    const aside = n % steps ? 7 * Math.sin(12.9898 * (n + 7 * flash)) : 0;
    pen.lineTo(x + aside, y - high - ((2 * half - high) * n) / steps);
  }
  pen.stroke();
}
