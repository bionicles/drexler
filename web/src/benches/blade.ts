// Two flat plates that hold each other, and a blade between them: how long the crack gets, and what one learns from that.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { length, percent, quantity, rounded } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { crack, gap, holds, shine, type Split, strains } from "./splitting";

/** What the plates are made of, how stiffly they bend, Pa, how long they are, m, and the waves of a light that goes through them, m. */
interface Plates {
  name: string;
  modulus: number;
  long: number;
  wave: number;
}
const SILICON: Plates = { name: "Silicon", modulus: 1.69e11, long: 0.1, wave: 1.1e-6 };

/** What is split, and what one wants to know. Energies are in J/m², and those that one can choose are given as powers of ten. */
export interface Joint {
  /** The question on the plan that this answers, and the same in words that fit below the picture. */
  question: string;
  asks: string;
  plates: Plates[];
  holds: string;
  energies: { least: number; most: number; usual: number };
  /** Thickness of the blade, m. */
  blade: number;
  open: string;
}

export const FLAT_FACES: Joint = {
  question: "adhesion",
  asks: "Would that help a hand carry a piece?",
  plates: [SILICON, { name: "Diamond", modulus: 1.16e12, long: 0.05, wave: 0.55e-6 }],
  holds: "Adhesion energy per unit area",
  energies: { least: -2.5, most: 0, usual: Math.log10(0.07) },
  blade: 0.05e-3,
  open: "The experiment would infer adhesion from the crack length. Here you set the adhesion.",
};
export const GROWN_SEAM: Joint = {
  question: "tough-joints",
  asks: "Would that survive a hard stop?",
  plates: [FLAT_FACES.plates[1]!],
  holds: "Energy per unit area to tear the joint",
  energies: { least: -1, most: 2, usual: Math.log10(7.18) },
  blade: 0.4e-3,
  open: "Press two bare diamond faces together in vacuum. Split the seam from one edge to measure its strength.",
};
/** Chips of silicon often break when they are stretched about so hard, Pa. It depends on how well their edges are made. */
const CHIPS_BREAK = 3e8;
/** How exactly one can read off the length of the crack. */
const READ = 0.03;
/** The blade goes in within so many seconds, and then rests. */
const TAKES = 5;
const RESTS = 3;
/** How far it goes in, as a share of the plate, and how far from the edge the plates begin in the picture. */
const DEEP = 0.22;
const LEFT = 0.1;

export function blade({ questions }: Facts, joint: Joint): HTMLElement {
  const limit = questions.find(({ id }) => id === joint.question)!.limit as { AtLeast: number };
  let plates = joint.plates[0]!;
  const usual = 10 ** joint.energies.usual;
  let energy = usual;
  let split: Split = { modulus: plates.modulus, plate: 0.5e-3, blade: joint.blade };

  /** How far the blade is in, m, and how far the crack is open. It cannot open what is not there. */
  const at = (seconds: number) => {
    const turn = seconds ? Math.min(1, (seconds % (TAKES + RESTS)) / TAKES) : 1;
    const blade = DEEP * plates.long * turn;
    return { blade, tip: Math.min(plates.long, blade + crack(split, energy)) };
  };
  const side = moving("Two plates from the side, and a blade that is pushed between them", 0.43, (paper, seconds) => fromSide(paper, split, plates.long, at(seconds), usual));
  const above = moving("The plates from above: bright and dark rings where they have opened", 0.42, (paper, seconds) => fromAbove(paper, split, plates, at(seconds)));

  const [long, learned, enough, note] = [make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    split = { ...split, modulus: plates.modulus };
    const open = crack(split, energy);
    write(long, length(open));
    const [low, high] = [1 + READ, 1 - READ].map((wrong) => holds(split, wrong * open)) as [number, number];
    write(learned, open > (1 - DEEP) * plates.long ? "Crack reaches the edge" : `${quantity(energy, "J/m²")} ± ${percent((high - low) / 2 / energy)}`);
    write(enough, energy >= limit.AtLeast ? `Yes: it takes ${quantity(limit.AtLeast, "J/m²")}` : `No: it takes ${quantity(limit.AtLeast, "J/m²")}`);
    write(
      note,
      open > (1 - DEEP) * plates.long
        ? "The plates come apart: they are too short for this blade."
        : plates === SILICON && strains(split, energy) > CHIPS_BREAK
          ? "Here, the plates themselves would probably break, and not the joint. Thicker plates would help."
          : open < 5 * split.plate
            ? "This crack is too short for the bending model. A thicker blade or thinner plates would help."
            : "Bright bands show where the plates separate. Between successive bands the gap grows by half a wavelength. The solid dark region is closed.",
    );
  };
  const choose = (index: number) => {
    plates = joint.plates[index]!;
    renew();
  };
  const box = bench(
    "Rehearsed",
    joint.open,
    ...(joint.plates.length > 1 ? [choice("Plates", joint.plates.map(({ name }) => name), choose)] : []),
    side,
    above,
    note,
    make(
      "div.mixer.named",
      {},
      slider(joint.holds, { least: joint.energies.least, most: joint.energies.most, step: 0.05, value: joint.energies.usual }, (value) => quantity((energy = 10 ** value), "J/m²"), () => renew()),
      slider("Blade thickness", { least: -6, most: Math.log10(joint.blade) + 0.6, step: 0.05, value: Math.log10(split.blade) }, (value) => length((split = { ...split, blade: 10 ** value }).blade), () => renew()),
      slider("Plate thickness", { least: 0.1, most: 1, step: 0.05, value: 1e3 * split.plate }, (value) => length((split = { ...split, plate: value / 1e3 }).plate), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Predicted crack length ahead of blade"), long),
      make("div", {}, make("dt", {}, `Inferred energy for a ${percent(READ)} length error`), learned),
      make("div", {}, make("dt", {}, joint.asks), enough),
    ),
  );
  renew();
  return box;
}

type State = { blade: number; tip: number };

/** Where a place along the plates is in the picture. */
const across = (width: number, long: number) => (metres: number) => width * (LEFT + (metres / long) * (1 - LEFT - 0.03));

function fromSide({ pen, width, height, colour }: Paper, split: Split, long: number, { blade, tip }: State, usual: number): void {
  const x = across(width, long);
  const [middle, thick] = [0.47 * height, 0.13 * height];
  // The widest gap there is, at the edge, fills the same part of the picture, however wide it is.
  const behind = tip - blade;
  const open = (metres: number) => (behind > 0 ? gap(split.blade, behind, tip - metres) : 0);
  const scale = (0.3 * height) / Math.max(gap(split.blade, crack(split, usual), crack(split, usual) + DEEP * long), open(0));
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
  pen.fillStyle = colour("ink");
  pen.textAlign = "left";
  pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillText(`Side · gap enlarged ${rounded(scale * long / (x(long) - x(0)))}×`, 0, 14, width);
  pen.fillText(`Crack · ${length(behind)}`, Math.min(x(blade), width / 2), height - 16);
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

function fromAbove({ pen, width, height, colour }: Paper, split: Split, { long, wave }: Plates, { blade, tip }: State): void {
  // Near the tip the opening grows as distance squared. Keep several fringes in view.
  const ahead = tip - blade;
  const span = ahead * Math.min(1, 2 * Math.sqrt(wave / split.blade));
  const dx = span / (0.8 * width);
  pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillStyle = colour("ink");
  pen.fillText(`Top · crack tip · view ${length(width * dx)} wide`, 0, 14, width);
  pen.fillStyle = colour("outline");
  pen.fillRect(0, 22, width, height - 22);
  pen.fillStyle = colour("teal");
  // One row per pixel. Average out bands finer than a pixel along either axis.
  for (let y = 22; y < height; y++) {
    const aside = 2 * (y + 0.5 - 22) / (height - 22) - 1;
    const bow = Math.min(0.012 * long, 0.15 * span);
    const edge = 0.8 * width + bow * aside ** 2 / dx;
    const blur = Math.max(dx, 4 * bow * Math.abs(aside) / (height - 22));
    for (let x = 0; x < edge; x++) {
      const back = (edge - x) * dx;
      const wide = gap(split.blade, ahead, back);
      pen.globalAlpha = shine(wide, wave, wide - gap(split.blade, ahead, back - blur));
      pen.fillRect(x, y, 1, 1);
    }
  }
  pen.globalAlpha = 1;
}
