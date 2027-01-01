// A stack of thin layers that is heated from above: how much of the heat is held up where faces only touch.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, quantity, rounded } from "../format";
import { bench, moving, plot, slider, type Paper } from "./bench";
import { conducts, resists, steps, type Stack } from "./stacking";

/** What the laser brings in, W/m²: a kilowatt on a square centimetre. */
const LASER = 1e7;

function rise({ layers, contacts }: ReturnType<typeof resists>): string {
  return `${rounded((layers + contacts) * LASER, 3)} K`;
}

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
    write(blame, `${rounded(100 * held.contacts / sum, 4)}%`);
    write(warmer, rise(held));
    write(enough, `${conducted >= limit.AtLeast ? "Yes" : "No"}: it takes ${quantity(limit.AtLeast, "W/(m·K)")}`);
  };
  const box = bench(
    "Rehearsed",
    "The test would measure how much heat crosses each contact between silicon layers.",
    plot(picture, "Depth", "Temperature above base (K)", `A laser supplies ${rounded(LASER / 1e6)} MW/m² at the top. Each step shows the drop across one contact. Gaps are enlarged.`, "↓"),
    make(
      "div.mixer.named",
      {},
      slider("Heat flow per square metre per degree", { least: 4.5, most: 8, step: 0.05, value: Math.log10(state.contact) }, (value) => `${rounded((state = { ...state, contact: 10 ** value }).contact / 1e6)} MW/(m²·K)`, () => renew()),
      slider("Layer thickness", { least: -8, most: -5, step: 0.05, value: Math.log10(state.thick) }, (value) => length((state = { ...state, thick: 10 ** value }).thick), () => renew()),
      slider("Layers", { least: 1, most: 12, step: 1, value: state.layers }, (value) => count((state = { ...state, layers: value }).layers), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Effective thermal conductivity"), whole),
      make("div", {}, make("dt", {}, "Share of thermal resistance at contacts"), blame),
      make("div", {}, make("dt", {}, "Temperature rise at the top"), warmer),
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
  pen.fillText("0 K", across(0), top - 10);
  pen.textAlign = "right";
  pen.fillText(rise(resists(stack)), across(1), top - 10);
  pen.fillText(`Depth ↓ ${length(stack.layers * stack.thick)}`, split, bottom + 10);
}
