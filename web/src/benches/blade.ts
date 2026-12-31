// Two flat plates that hold each other, and a blade between them: how long the crack gets, and what one learns from that.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { length, percent, quantity } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { crack, gap, holds, shine, type Split } from "./splitting";

/** What the plates are made of, how stiffly they bend, Pa, how long they are, m, and the waves of a light that goes through them, m. */
const PLATES = [
  { name: "Silicon", modulus: 1.69e11, long: 0.1, wave: 1.1e-6 },
  { name: "Diamond", modulus: 1.16e12, long: 0.05, wave: 0.55e-6 },
];
/** How exactly one can read off the length of the crack. */
const READ = 0.03;
/** The blade goes in within so many seconds, and then rests. */
const TAKES = 5;
const RESTS = 3;
/** How far it goes in, as a share of the plate, and how far from the edge the plates begin in the picture. */
const DEEP = 0.22;
const LEFT = 0.1;

export function blade({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "adhesion")!.limit as { AtLeast: number };
  let plates = PLATES[0]!;
  let energy = 0.07;
  let split: Split = { modulus: plates.modulus, plate: 0.5e-3, blade: 0.05e-3 };

  /** How far the blade is in, m, and how far the crack is open. It cannot open what is not there. */
  const at = (seconds: number) => {
    const turn = seconds ? Math.min(1, (seconds % (TAKES + RESTS)) / TAKES) : 1;
    const blade = DEEP * plates.long * turn;
    return { blade, tip: Math.min(plates.long, blade + crack(split, energy)) };
  };
  const side = moving("Two plates from the side, and a blade that is pushed between them", 0.36, (paper, seconds) => fromSide(paper, split, plates.long, at(seconds)));
  const above = moving("The plates from above: bright and dark rings where they have opened", 0.42, (paper, seconds) => fromAbove(paper, split, plates, at(seconds)));

  const [long, learned, enough, note] = [make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    split = { ...split, modulus: plates.modulus };
    const open = crack(split, energy);
    write(long, length(open));
    const [low, high] = [1 + READ, 1 - READ].map((wrong) => holds(split, wrong * open)) as [number, number];
    write(learned, `${quantity(energy, "J/m²")}, give or take ${percent((high - low) / 2 / energy)}`);
    write(enough, energy >= limit.AtLeast ? `Yes: it takes ${quantity(limit.AtLeast, "J/m²")}` : `No: it takes ${quantity(limit.AtLeast, "J/m²")}`);
    write(
      note,
      open > (1 - DEEP) * plates.long
        ? "The plates come apart: they are too short for this blade."
        : open < 5 * split.plate
          ? "The crack is so short that these simple sums are no longer right. A thicker blade or thinner plates would help."
          : "From the side, all gaps are drawn far too wide. From above, light of one colour shows rings: from one to the next, the gap is wider by half a wave.",
    );
  };
  const box = bench(
    "Rehearsed",
    "How strongly clean diamond faces hold is what the experiment would find out. Here you choose it, and see what one would see.",
    choice("Plates", PLATES.map(({ name }) => name), (index) => {
      plates = PLATES[index]!;
      renew();
    }),
    side,
    above,
    note,
    make(
      "div.mixer.named",
      {},
      slider("The faces hold with", { least: -2.5, most: 0, step: 0.05, value: Math.log10(energy) }, (value) => quantity((energy = 10 ** value), "J/m²"), () => renew()),
      slider("The blade is as thick as", { least: -6, most: -3.7, step: 0.05, value: Math.log10(split.blade) }, (value) => length((split = { ...split, blade: 10 ** value }).blade), () => renew()),
      slider("Each plate is as thick as", { least: 0.1, most: 1, step: 0.05, value: 1e3 * split.plate }, (value) => length((split = { ...split, plate: value / 1e3 }).plate), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "The crack runs ahead of the blade by"), long),
      make("div", {}, make("dt", {}, `What one learns, if the length is right to ${percent(READ)}`), learned),
      make("div", {}, make("dt", {}, "Would that hold blocks together every day?"), enough),
    ),
  );
  renew();
  return box;
}

type State = { blade: number; tip: number };

/** Where a place along the plates is in the picture. */
const across = (width: number, long: number) => (metres: number) => width * (LEFT + (metres / long) * (1 - LEFT - 0.03));

function fromSide({ pen, width, height, colour }: Paper, split: Split, long: number, { blade, tip }: State): void {
  const x = across(width, long);
  const [middle, thick] = [0.5 * height, 0.17 * height];
  // The widest gap there is, at the edge, fills the same part of the picture, however wide it is.
  const behind = tip - blade;
  const open = (metres: number) => (behind > 0 ? gap(split.blade, behind, tip - metres) : 0);
  const scale = (0.3 * height) / Math.max(gap(split.blade, crack(split, 0.07), crack(split, 0.07) + DEEP * long), open(0));
  pen.lineWidth = 1.5;
  for (const side of [1, -1]) {
    pen.beginPath();
    for (let n = 0; n <= 80; n++) pen.lineTo(x((n / 80) * long), middle - side * 0.5 * scale * open((n / 80) * long));
    for (let n = 80; n >= 0; n--) pen.lineTo(x((n / 80) * long), middle - side * (0.5 * scale * open((n / 80) * long) + thick));
    pen.closePath();
    pen.fillStyle = colour("teal");
    pen.fill();
    pen.strokeStyle = colour("outline");
    pen.stroke();
  }
  // The blade touches both plates at its end.
  const high = Math.max(2, 0.5 * scale * split.blade);
  pen.beginPath();
  pen.moveTo(x(blade), middle - high);
  pen.lineTo(0, middle - high);
  pen.lineTo(0, middle + high);
  pen.lineTo(x(blade), middle + high);
  pen.closePath();
  pen.fillStyle = colour("mustard");
  pen.fill();
  pen.stroke();
  if (blade <= 0) return;
  // How long the crack is.
  const y = height - 6;
  pen.strokeStyle = colour("coral");
  pen.lineWidth = 2;
  pen.beginPath();
  for (const [from, to] of [[[x(blade), y - 5], [x(blade), y + 5]], [[x(blade), y], [x(tip), y]], [[x(tip), y - 5], [x(tip), y + 5]]] as const) {
    pen.moveTo(...from);
    pen.lineTo(...to);
  }
  pen.stroke();
}

function fromAbove({ pen, width, height, colour }: Paper, split: Split, { long, wave }: (typeof PLATES)[number], { blade, tip }: State): void {
  const x = across(width, long);
  const [top, bottom] = [0.06 * height, 0.94 * height];
  const point = 1 / (x(1) - x(0));
  const open = (metres: number) => (tip > blade ? gap(split.blade, tip - blade, tip - metres) : 0);
  pen.fillStyle = colour("outline");
  pen.fillRect(x(0), top, x(long) - x(0), bottom - top);
  // At the sides, plates are easier to part, so that the tip runs back a little there.
  pen.fillStyle = colour("teal");
  // Whole points only: where two halves meet, one would see a line.
  const strips = 24;
  const [columns, edges] = [Math.round(x(0)), Array.from({ length: strips + 1 }, (_, strip) => Math.round(top + ((bottom - top) * strip) / strips))];
  for (let strip = 0; strip < strips; strip++) {
    const aside = (2 * (strip + 0.5)) / strips - 1;
    const back = 0.012 * long * aside ** 2;
    for (let at = columns; at < Math.min(x(tip + back), x(long)); at++) {
      const metres = (at - x(0)) * point - back;
      const wide = open(metres);
      pen.globalAlpha = shine(wide, wave, Math.abs(wide - open(metres + point)));
      pen.fillRect(at, edges[strip]!, 1, edges[strip + 1]! - edges[strip]!);
    }
  }
  pen.globalAlpha = 1;
  pen.fillStyle = colour("mustard");
  if (blade > 0) pen.fillRect(0, 0.5 * height - 0.25 * height, x(blade), 0.5 * height);
}
