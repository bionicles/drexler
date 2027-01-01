// The whole round as a machine with states: how likely it is that every step is good enough, at any temperature and for any time, and
// where it is most likely.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, percent, rounded } from "../format";
import { choice, moving, plot, slider, type Paper } from "./bench";
import type { Step } from "./round";
import { type Named, states, TOO_LOW, TOOLS } from "./states";
import { all, type Best, chance, landscape, lengthened } from "./valleys";

/** Where to search: from -120 to 330 °C, and for so many times from a hundredth of what the film has to the longest there is. */
// BIPM, 2019, SI Brochure §2.3.1, https://doi.org/10.59161/AUEZ1291
const ZERO_C = 273.15;
const KELVINS = Array.from({ length: 46 }, (_, n) => ZERO_C - 120 + 10 * n);
const LEAST = -2;
const ROWS = 20;
/** How far the errors of one accurate method lie apart, over 76 reactions whose hills are known, eV: r2SCAN (arXiv:2008.03374, table S8). */
const SPREAD = 0.16;

export function machine({ exhaust: { missed }, stays, roller, warm: temperatures }: Facts, steps: Step[]): HTMLElement[] {
  let [kelvin, power, off, visits, keeps] = [temperatures[1], 0, SPREAD, 1, TOOLS[0].keeps as number];
  let held = 0;
  // Whoever stays longer turns more slowly, and waits longer in between. Up to ten times as many mills could make up for that.
  const most = 1;
  const powers = Array.from({ length: ROWS }, (_, n) => LEAST + ((most - LEAST) * n) / (ROWS - 1));
  const times = powers.map((power) => 10 ** power);
  let named: Named[] = [];
  let found: ReturnType<typeof landscape>;
  const survey = () => {
    named = states(steps, stays, visits, { keeps, waits: roller.waits }, TOOLS[held]!.changes);
    found = landscape(named.map(({ state }) => state), KELVINS, times, missed, off);
  };
  survey();
  const here = () => all(named.map(({ state }) => state), kelvin, 10 ** power, missed, off);
  const each = () => named.map(({ name, state }) => ({ name, share: chance(lengthened(state, 10 ** power), kelvin, missed, off) }));

  const map = moving("How likely it is that all steps are good enough, for every temperature and every time that tools stay", 0.72, (paper) =>
    land(paper, found, { kelvin, longer: 10 ** power, chance: here() }, stays, powers),
  );
  const list = moving("How likely each step is to be good enough", 0.6, (paper) => bars(paper, each()));
  const [now, best, pace] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    write(now, percent(here()));
    write(best, `${percent(found.best.chance)}, at ${Math.round(found.best.kelvin - ZERO_C)} °C and ${moment(stays * found.best.longer)}`);
    write(pace, `${rounded(10 ** -power)} times nominal tool speed`);
  };
  const again = () => {
    survey();
    renew();
  };
  const [warm, long] = [
    slider("Temperature of the mill", { least: KELVINS[0]!, most: KELVINS.at(-1)!, step: 5, value: kelvin }, (value) => `${Math.round((kelvin = value) - ZERO_C)} °C`, () => renew()),
    slider("Contact time per step", { least: LEAST, most, step: 1 / (ROWS - 1), value: power }, (value) => moment(stays * 10 ** (power = value)), () => renew()),
  ];
  const unsure = slider("Typical error in each energy barrier", { least: 0.02, most: 0.3, step: 0.01, value: off }, (value) => `${rounded((off = value))} eV`, again);
  const firmly = slider("Binding energy of the loaded molecule", { least: 0.8, most: 2, step: 0.01, value: keeps }, (value) => `${rounded((keeps = value), 3)} eV`, again);
  const twice = choice("Attempts to cap the block with hydrogen", ["Once", "Twice"], (index) => {
    visits = index + 1;
    again();
  });
  const move = (label: HTMLElement, value: number) => {
    const input = label.querySelector("input")!;
    input.value = String(value);
    input.dispatchEvent(new Event("input"));
  };
  const tool = choice("Atoms holding the molecule", TOOLS.map(({ name }) => name), (index) => {
    held = index;
    // Moving this slider reckons everything again.
    move(firmly, TOOLS[index]!.keeps);
  });
  const go = make("button.plain", { type: "button" }, "Use the best settings");
  go.addEventListener("click", () => {
    const { kelvin, longer } = found.best;
    move(warm, kelvin);
    move(long, Math.log10(longer));
  });
  renew();
  return [
    make("p", {}, "Which temperature and contact time give every step the best chance of meeting its error limit?"),
    plot(map, "Contact time per step (log scale)", "Mill temperature", "Stronger teal means a higher chance that all modelled steps pass. The ring marks the best settings tested. The dot marks yours."),
    make("p", {}, "Each tool gets one loading attempt. We leave out the unknown cost of opening the pocket. A tool carrying hydrogen can try three crystals in turn. Only the final hydrogen coating gets an optional second attempt."),
    twice,
    tool,
    make("div.mixer.named", {}, warm, long, unsure, firmly),
    go,
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Chance all steps meet their limits"), now),
      make("div", {}, make("dt", {}, "Best settings tested"), best),
      make("div", {}, make("dt", {}, "Tool speed alone, before cooling, gas supply and rejects"), pace),
    ),
    make("p", {}, "Chance each step meets its limit"),
    list,
    make("small", {}, `At nominal speed each contact lasts ${moment(stays)}. Ten times as long would require ten times as many mills to maintain output. We add ${TOO_LOW.r2scan} or ${TOO_LOW.pbe0} eV to positive barriers to allow for the average error of each method.`),
    make("small", {}, "The estimate treats errors as independent. It omits hydrogen tunnelling, unknown side reactions and the last bonds of alternate pairs. Only four frames of the landing have detailed calculations. The second hydrogen transfer with silicon relies on an approximate model. We do not know how long the tool holds the remaining atoms."),
  ];
}

function land({ pen, width, height, colour }: Paper, { chances, best }: ReturnType<typeof landscape>, now: Best, stays: number, powers: number[]): void {
  const [left, right, top, bottom] = [53, width - 16, 49, height - 29];
  const [wide, tall] = [(right - left) / KELVINS.length, (bottom - top) / powers.length];
  const across = (kelvin: number) => left + ((kelvin - KELVINS[0]!) / 10 + 0.5) * wide;
  const up = (longer: number) => bottom - (((Math.log10(longer) - LEAST) / (powers[1]! - LEAST)) + 0.5) * tall;
  const tint = (chance: number) => {
    pen.fillStyle = colour("teal");
    pen.globalAlpha = Math.sqrt(chance);
  };
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textAlign = "left";
  pen.textBaseline = "middle";
  [0, 0.1, 0.25, 0.5, 1].forEach((p, i) => {
    const x = i * width / 5;
    tint(p);
    pen.fillRect(x, 5, 12, 12);
    pen.globalAlpha = 1;
    pen.strokeStyle = colour("quiet");
    pen.lineWidth = 1;
    pen.strokeRect(x, 5, 12, 12);
    pen.fillStyle = colour("ink");
    pen.fillText(percent(p), x + 16, 11, width / 5 - 17);
  });
  chances.forEach((row, t) =>
    row.forEach((chance, k) => {
      tint(chance);
      // Whole points only, or one would see a grid.
      const [x, y] = [Math.round(left + k * wide), Math.round(bottom - (t + 1) * tall)];
      pen.fillRect(x, y, Math.round(left + (k + 1) * wide) - x, Math.round(bottom - t * tall) - y);
    }),
  );
  pen.globalAlpha = 1;
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.fillStyle = colour("quiet");
  pen.textBaseline = "middle";
  pen.textAlign = "right";
  for (const longer of [0.01, 0.1, 1, 10]) pen.fillText(short(stays * longer), left - 6, up(longer));
  pen.textAlign = "center";
  for (const celsius of [-100, 0, 100, 200, 300]) pen.fillText(`${celsius} °C`, across(celsius + ZERO_C), bottom + 12);
  const [bx, by] = [across(best.kelvin), up(best.longer)];
  pen.lineWidth = 5;
  pen.strokeStyle = colour("paper");
  pen.beginPath();
  pen.arc(bx, by, 9, 0, 2 * Math.PI);
  pen.stroke();
  pen.lineWidth = 2.5;
  pen.strokeStyle = colour("ink");
  pen.stroke();
  const [x, y] = [across(now.kelvin), up(now.longer)];
  pen.beginPath();
  pen.arc(x, y, 6, 0, 2 * Math.PI);
  pen.fillStyle = colour("coral");
  pen.fill();
  pen.lineWidth = 2;
  pen.strokeStyle = colour("paper");
  pen.stroke();
  pen.fillStyle = colour("ink");
  pen.textAlign = "center";
  const marks: ["ink" | "coral", string][] = [["ink", `○ Best ${percent(best.chance)}   `], ["coral", "●"], ["ink", ` Selected ${percent(now.chance)}`]];
  pen.textAlign = "left";
  let at = (width - marks.reduce((sum, [, text]) => sum + pen.measureText(text).width, 0)) / 2;
  for (const [ink, text] of marks) {
    pen.fillStyle = colour(ink);
    pen.fillText(text, at, 29);
    at += pen.measureText(text).width;
  }
}

/** Times as short as they fit beside the picture. */
function short(seconds: number): string {
  return seconds < 1e-3 ? `${rounded(1e6 * seconds)} µs` : `${rounded(1e3 * seconds)} ms`;
}

/** One bar for each state, so that one sees which is the weakest. */
function bars({ pen, width, height, colour }: Paper, all: { name: string; share: number }[]): void {
  const each = height / all.length;
  const [left, right] = [0.52 * width, width - 60];
  pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  const weakest = Math.min(...all.map(({ share }) => share));
  all.forEach(({ name, share }, n) => {
    const y = (n + 0.5) * each;
    pen.fillStyle = colour(share === weakest ? "ink" : "quiet");
    pen.textAlign = "left";
    pen.fillText(name, 0, y, left - 10);
    pen.fillStyle = colour("line");
    pen.fillRect(left, y - 4, right - left, 8);
    pen.fillStyle = colour(share === weakest ? "coral" : "teal");
    pen.fillRect(left, y - 4, share * (right - left), 8);
    pen.fillStyle = colour("ink");
    pen.textAlign = "right";
    pen.fillText(percent(share), width, y, width - right - 3);
  });
}
