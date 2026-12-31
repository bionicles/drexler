// The whole round as a machine with states: how likely it is that every step is good enough, at any temperature and for any time, and
// where it is most likely.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, percent, rounded } from "../format";
import { choice, moving, slider, type Paper } from "./bench";
import type { Step } from "./round";
import { DEPTHS, type Named, states, together, TOOLS } from "./states";
import { all, type Best, chance, landscape, lengthened } from "./valleys";

/** Where to search: from -120 to 330 °C, and for so many times from a hundredth of what the film has to the longest there is. */
const KELVINS = Array.from({ length: 46 }, (_, n) => 153 + 10 * n);
const LEAST = -2;
const ROWS = 20;
/** The mill of the film, K. */
const MILL = 348;

export function machine({ exhaust: { missed }, stays, roller }: Facts, steps: Step[]): HTMLElement[] {
  let [kelvin, power, off, visits, keeps] = [MILL, 0, 0.1, 1, TOOLS[0].keeps as number];
  let [held, deep]: [number, number] = [0, 0];
  // Whoever stays longer turns more slowly, and waits longer in between. Up to ten times as many mills could make up for that.
  const most = 1;
  const powers = Array.from({ length: ROWS }, (_, n) => LEAST + ((most - LEAST) * n) / (ROWS - 1));
  const times = powers.map((power) => 10 ** power);
  let named: Named[] = [];
  let found: ReturnType<typeof landscape>;
  const survey = () => {
    named = states(steps, stays, visits, { keeps, waits: roller.waits }, together(TOOLS[held]!.changes, DEPTHS[deep]!.changes));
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
    write(best, `${percent(found.best.chance)}, at ${Math.round(found.best.kelvin - 273)} °C and ${moment(stays * found.best.longer)}`);
    write(pace, `${rounded(10 ** -power)} a day`);
  };
  const again = () => {
    survey();
    renew();
  };
  const [warm, long] = [
    slider("Temperature of the mill", { least: KELVINS[0]!, most: KELVINS.at(-1)!, step: 5, value: kelvin }, (value) => `${Math.round((kelvin = value) - 273)} °C`, () => renew()),
    slider("Tools stay in each place for", { least: LEAST, most, step: 0.01, value: power }, (value) => moment(stays * 10 ** (power = value)), () => renew()),
  ];
  const unsure = slider("Our hills may be off by", { least: 0.02, most: 0.3, step: 0.01, value: off }, (value) => `${rounded((off = value))} eV`, again);
  const firmly = slider("A loaded tool holds its molecule with", { least: 0.8, most: 2, step: 0.01, value: keeps }, (value) => `${rounded((keeps = value), 3)} eV`, again);
  const twice = choice("Where it does no harm, tools come", ["Once", "Twice"], (index) => {
    visits = index + 1;
    again();
  });
  const move = (label: HTMLElement, value: number) => {
    const input = label.querySelector("input")!;
    input.value = String(value);
    input.dispatchEvent(new Event("input"));
  };
  const tool = choice("The two atoms that hold the molecule are", TOOLS.map(({ name }) => name), (index) => {
    held = index;
    // Moving this slider reckons everything again.
    move(firmly, TOOLS[index]!.keeps);
  });
  const depth = choice("Before the first bond to the diamond, the tool goes down", DEPTHS.map(({ name }) => name), (index) => {
    deep = index;
    again();
  });
  const go = make("button.plain", { type: "button" }, "Go to the best place");
  go.addEventListener("click", () => {
    const { kelvin, longer } = found.best;
    move(warm, kelvin);
    move(long, Math.log10(longer));
  });
  renew();
  return [
    make("p", {}, "The round as a machine with states: each step is a valley with a right pass, the way back, and wrong passes, as far as we know them. At which temperature, and for how long, is it most likely that all of them are good enough for a block?"),
    map,
    make("p", {}, "Whoever misses could try again where that does no harm: when tools are loaded, when takers give their hydrogen away, and at the top of a block. How often do tools come there?"),
    twice,
    make("p", {}, "How far does the tool go down before the first bond to the diamond, and what are the two atoms that hold the molecule?"),
    depth,
    tool,
    make("div.mixer.named", {}, warm, long, unsure, firmly),
    go,
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Chance that all steps in this picture pass, here"), now),
      make("div", {}, make("dt", {}, "At the best place"), best),
      make("div", {}, make("dt", {}, "Cars that the mills of the film could then feed"), pace),
    ),
    list,
    make("small", {}, "The darker, the more likely. A ring marks the best place, and a dot where you are. The longer tools stay, the more slowly drums turn: with the mills of the film, a car a day leaves each tool 12 microseconds. At the upper edge, it would take ten times as many mills. What an atom of silicon changes is reckoned less accurately than the rest: the second hydrogen only by a learned force field. With the lower tool, only the first bond of the landing has been calculated. The second hydrogen is reckoned as if the pair stood upright already, which costs 0.7 eV: the way from its true state is being checked. How long the tool keeps what is left after each hydrogen, nobody has worked out. For steps without a known wrong pass, only the right pass and the way back count. Errors of different steps are taken as independent, although one method may be wrong in the same way everywhere."),
  ];
}

function land({ pen, width, height, colour }: Paper, { chances, best }: ReturnType<typeof landscape>, now: Best, stays: number, powers: number[]): void {
  const [left, right, top, bottom] = [52, width - 8, 8, height - 36];
  const [wide, tall] = [(right - left) / KELVINS.length, (bottom - top) / powers.length];
  const across = (kelvin: number) => left + ((kelvin - KELVINS[0]!) / 10 + 0.5) * wide;
  const up = (longer: number) => bottom - (((Math.log10(longer) - LEAST) / (powers[1]! - LEAST)) + 0.5) * tall;
  pen.fillStyle = colour("line");
  pen.fillRect(left, top, right - left, bottom - top);
  pen.fillStyle = colour("teal");
  chances.forEach((row, t) =>
    row.forEach((chance, k) => {
      if (chance < 0.005) return;
      // Small chances stay visible.
      pen.globalAlpha = Math.min(1, chance ** 0.7);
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
  for (const celsius of [-100, 0, 100, 200, 300]) pen.fillText(`${celsius} °C`, across(celsius + 273), bottom + 12);
  pen.fillText("Temperature of the mill", 0.5 * (left + right), bottom + 28);
  const label = (text: string, x: number, y: number) => {
    pen.lineWidth = 4;
    pen.lineJoin = "round";
    pen.strokeStyle = colour("paper");
    pen.strokeText(text, x, y);
    pen.fillStyle = colour("ink");
    pen.fillText(text, x, y);
  };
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
  pen.textAlign = "left";
  label(percent(best.chance), bx + 14, by);
  // The dot has its own number, unless both would lie on each other.
  if (Math.hypot(x - bx, y - by) > 34) label(percent(now.chance), x + 11, y);
}

/** Times as short as they fit beside the picture. */
function short(seconds: number): string {
  return seconds < 1e-3 ? `${rounded(1e6 * seconds)} µs` : `${rounded(1e3 * seconds)} ms`;
}

/** One bar for each state, so that one sees which is the weakest. */
function bars({ pen, width, height, colour }: Paper, all: { name: string; share: number }[]): void {
  const each = height / all.length;
  const [left, right] = [0.52 * width, width - 44];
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
    pen.fillText(percent(share), width, y);
  });
}
