// A stack of thin layers that is heated from above: how much of the heat is held up where faces only touch.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, percent, quantity, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { conducts, resists, steps, type Stack } from "./stacking";

/** What the laser brings in, W/m²: a kilowatt on a square centimetre. */
const LASER = 1e7;

export function stack({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "conduction")!.limit as { AtLeast: number };
  let state: Stack = { layers: 6, thick: 1e-7, contact: 1e6 };

  const picture = moving("Layers on top of each other, warm above and cool below, and how warm it is at every depth", 0.7, (paper, seconds) => layers(paper, state, seconds));
  const [whole, blame, warmer, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const held = resists(state);
    const sum = held.layers + held.contacts;
    const conducted = conducts(state);
    write(whole, quantity(conducted, "W/(m·K)"));
    write(blame, percent(held.contacts / sum));
    write(warmer, `${rounded(sum * LASER)} degrees`);
    write(enough, `${conducted >= limit.AtLeast ? "Yes" : "No"}: it takes ${quantity(limit.AtLeast, "W/(m·K)")}`);
  };
  const box = bench(
    "Rehearsed",
    "How much heat crosses faces that only touch is what the experiment would find out. Here you choose it. The layers are of silicon.",
    picture,
    make(
      "div.mixer.named",
      {},
      slider("A square metre of contact lets through, for each degree", { least: 4.5, most: 8, step: 0.05, value: Math.log10(state.contact) }, (value) => `${rounded((state = { ...state, contact: 10 ** value }).contact / 1e6)} MW`, () => renew()),
      slider("Each layer is as thick as", { least: -8, most: -5, step: 0.05, value: Math.log10(state.thick) }, (value) => length((state = { ...state, thick: 10 ** value }).thick), () => renew()),
      slider("Layers", { least: 1, most: 12, step: 1, value: state.layers }, (value) => count((state = { ...state, layers: value }).layers), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "The stack conducts like a material with"), whole),
      make("div", {}, make("dt", {}, "Of what holds up the heat, the contacts are"), blame),
      make("div", {}, make("dt", {}, "Under a strong laser, the top gets warmer by"), warmer),
      make("div", {}, make("dt", {}, "Would that do for our mills?"), enough),
    ),
  );
  renew();
  return box;
}

/** The layers at the left, and how warm it is at the same height at the right. */
function layers({ pen, width, height, colour }: Paper, stack: Stack, seconds: number): void {
  const [left, split, right] = [0.02 * width, 0.5 * width, 0.96 * width];
  const [top, bottom] = [0.16 * height, 0.9 * height];
  const between = Math.min(5, (0.25 * (bottom - top)) / stack.layers);
  const tall = (bottom - top - between * (stack.layers - 1)) / stack.layers;
  const warm = steps(stack);
  const across = (share: number) => split + 14 + share * (right - split - 14);
  warm.forEach(([upper, lower], n) => {
    const y = top + n * (tall + between);
    // Red over blue-green, as much as it is warm.
    pen.fillStyle = colour("teal");
    pen.fillRect(left, y, split - left, tall);
    pen.fillStyle = colour("coral");
    for (let row = 0; row < Math.ceil(tall); row++) {
      pen.globalAlpha = upper + ((row + 0.5) / tall) * (lower - upper);
      pen.fillRect(left, y + row, split - left, Math.min(1, tall - row));
    }
    pen.globalAlpha = 1;
  });
  // Heat comes in from above, and runs down through the contacts.
  pen.strokeStyle = colour("mustard");
  pen.lineWidth = 2.5;
  pen.lineCap = "round";
  for (let ray = 0; ray < 5; ray++) {
    const x = left + ((ray + 0.5) / 5) * (split - left);
    const y = ((seconds * 0.8 + ray * 0.37) % 1) * (top - 12);
    pen.beginPath();
    pen.moveTo(x, y);
    pen.lineTo(x, y + 9);
    pen.stroke();
  }
  pen.strokeStyle = colour("line");
  pen.lineWidth = 1;
  pen.beginPath();
  for (const share of [0, 1]) {
    pen.moveTo(across(share), top);
    pen.lineTo(across(share), bottom);
  }
  pen.stroke();
  pen.strokeStyle = colour("coral");
  pen.lineWidth = 2;
  pen.lineJoin = "round";
  pen.beginPath();
  warm.forEach(([upper, lower], n) => {
    const y = top + n * (tall + between);
    pen.lineTo(across(upper), y);
    pen.lineTo(across(lower), y + tall);
  });
  pen.stroke();
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillStyle = colour("quiet");
  pen.textBaseline = "middle";
  pen.textAlign = "left";
  pen.fillText("Cool", across(0), top - 10);
  pen.textAlign = "right";
  pen.fillText("Warm", across(1), top - 10);
}
