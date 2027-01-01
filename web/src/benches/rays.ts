// Diamond powder beside a source of gamma rays: how many flaws do thousands of years of natural radiation leave?

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, duration, percent, rounded } from "../format";
import { dose, flaws, years } from "./ageing";
import { bench, moving, slider, type Paper } from "./bench";

/** A spectrometer that counts loose electrons needs about so many in its sample, which weighs a gram. */
const SEEN = 1e12;
const SAMPLE = 1e-3;
/** The whole run takes so long in the picture, s, and then rests. */
const SHOWS = 10;
const RESTS = 2;
/** Rays that cross the picture in that time, and flaws in it at the end if every 100 eV leave one. */
const RAYS = 90;
const MARKS = 160;

interface Ray {
  /** Where it crosses the left and the right side, 0–1, and when, 0–1. */
  from: number;
  to: number;
  when: number;
}

export function rays({ motor_mass }: Facts): HTMLElement {
  const exposure = flaws(1, 15 / years(1), motor_mass);
  const limit = -Math.log1p(-0.02) / exposure;
  let [each, grays, hours] = [0.1, 1000, 24];
  const all: Ray[] = Array.from({ length: RAYS }, (_, n) => ({ from: Math.random(), to: Math.random(), when: (n + Math.random()) / RAYS }));
  // Where flaws would be, and which ray left them.
  const marks = Array.from({ length: MARKS }, () => ({ along: Math.random(), ray: all[Math.floor(Math.random() * RAYS)]!, luck: Math.random() }));

  const picture = moving("Rays cross a block of diamond. Where they leave a flaw, there is a red dot", 0.62, (paper, seconds) => {
    const turn = seconds ? Math.min(1, (seconds % (SHOWS + RESTS)) / SHOWS) : 1;
    const shown = marks.filter(({ luck, ray }) => luck < each && ray.when < turn);
    block(paper, all, shown, turn);
    write(says, `So far, ${duration(turn * hours * 3600)} of exposure equals ${count(years(dose(grays, turn * hours)))} years of natural radiation.`);
  });
  const says = make("small", {}, "");
  const [ages, found, seen, verdict] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const energy = dose(grays, hours);
    const number = flaws(each, energy, SAMPLE);
    write(ages, `${count(years(energy))} years`);
    write(found, count(number));
    write(seen, number < SEEN ? `Too few: it takes about ${count(SEEN)}` : `Yes, to ${percent(Math.max(0.05, Math.sqrt(SEEN / number)))} or so`);
    write(verdict, `${each <= limit ? "Yes" : "No"}. ${percent(-Math.expm1(-each * exposure))} fail in 15 years if one flaw disables a motor block. The limit is 2%.`);
  };
  const box = bench(
    "Rehearsed",
    "The test would count defects. Their location matters. Small vibrating parts made of the same diamond could reveal damage.",
    picture,
    says,
    make("small", {}, "Lines trace rays through the diamond lattice. Large dots mark defects."),
    make(
      "div.mixer.named",
      {},
      slider("Flaws for every 100 eV", { least: -3, most: 0, step: 0.05, value: Math.log10(each) }, (value) => rounded((each = 10 ** value)), () => renew()),
      slider("Radiation dose rate", { least: 0, most: 4, step: 0.1, value: Math.log10(grays) }, (value) => `${count((grays = 10 ** value))} grays an hour`, () => renew()),
      slider("Total exposure time", { least: 1, most: 100, step: 1, value: hours }, (value) => `${(hours = value)} h`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Natural equivalent of full exposure"), ages),
      make("div", {}, make("dt", {}, "Flaws in a gram of powder"), found),
      make("div", {}, make("dt", {}, "Can one count them?"), seen),
      make("div", {}, make("dt", {}, "Few enough for motor blocks?"), verdict),
    ),
  );
  renew();
  return box;
}

function block({ pen, width, height, colour }: Paper, all: Ray[], shown: { along: number; ray: Ray }[], turn: number): void {
  const [left, right] = [0.12 * width, 0.94 * width];
  const [top, bottom] = [0.06 * height, 0.94 * height];
  pen.fillStyle = colour("line");
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  pen.fillRect(left, top, right - left, bottom - top);
  pen.strokeRect(left, top, right - left, bottom - top);
  // Rows of atoms.
  pen.fillStyle = colour("teal");
  pen.globalAlpha = 0.5;
  const each = (right - left) / 26;
  for (let x = left + 0.5 * each, column = 0; x < right; x += each, column++) {
    for (let y = top + (column % 2 ? 1 : 0.5) * each; y < bottom - 0.3 * each; y += each) {
      pen.beginPath();
      pen.arc(x, y, 0.2 * each, 0, 2 * Math.PI);
      pen.fill();
    }
  }
  pen.globalAlpha = 1;
  const at = ({ from, to }: Ray, along: number): [number, number] => [left + along * (right - left), top + (from + along * (to - from)) * (bottom - top)];
  // Each ray flashes, and is gone.
  for (const ray of all) {
    const since = turn - ray.when;
    if (since < 0 || since > 0.035) continue;
    pen.globalAlpha = 1 - since / 0.07;
    pen.strokeStyle = colour("mustard");
    pen.lineWidth = 2.5;
    pen.beginPath();
    pen.moveTo(0, at(ray, 0)[1]);
    pen.lineTo(...at(ray, 0));
    pen.lineTo(...at(ray, 1));
    pen.strokeStyle = colour("outline");
    pen.lineWidth = 4;
    pen.stroke();
    pen.strokeStyle = colour("mustard");
    pen.lineWidth = 2;
    pen.stroke();
  }
  pen.globalAlpha = 1;
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1;
  pen.fillStyle = colour("coral");
  for (const { along, ray } of shown) {
    pen.beginPath();
    pen.arc(...at(ray, along), 0.32 * each, 0, 2 * Math.PI);
    pen.fill();
    pen.stroke();
  }
}
