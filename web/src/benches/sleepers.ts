// A hundred tools that something has excited, all at once: how fast do they calm down, and how many are still idle when they leave?

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, rounded } from "../format";
import { bench, moving, plot, slider, type Paper } from "./bench";
import { excited, idle, slowest } from "./calming";

const TOOLS = 100;
const ROW = 20;
/** In the picture, tools calm down within so many seconds on average, and all start again after a while. */
const SHOWN = 2;
const ROUND = 14;

export function sleepers({ exhaust: { missed }, stays }: Facts): HTMLElement {
  let [energy, kelvin, calms] = [0.21, 350, 1e-7];
  let lasts = draw();
  let begun = 0;
  let shown = 0;

  /** How long each stays excited, in average times. */
  function draw(): number[] {
    return Array.from({ length: TOOLS }, () => -Math.log(1 - Math.random()));
  }
  const picture = moving("A hundred tools from below. Excited ones are red, and those that have calmed down are blue-green", 0.34, (paper, seconds) => {
    shown = seconds;
    if (seconds - begun > ROUND) [lasts, begun] = [draw(), seconds];
    const passed = seconds ? (seconds - begun) / SHOWN : 1;
    crowd(paper, lasts, passed);
    const left = lasts.filter((lasts) => lasts > passed).length;
    write(says, `All ${TOOLS} start excited. After ${moment(passed * calms)}, ${left} remain excited (large dots).`);
  });
  const says = make("small", {}, "");
  const chart = moving("The share of idle tools, against the time that they stay", 0.6, (paper) => decay(paper, excited(energy, kelvin), calms, stays, missed));
  const [arrive, leave, may, verdict] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const rare = (share: number) => (share > 0.01 ? `${rounded(100 * share)} in 100` : share < 1e-15 ? "less than one in a quadrillion" : `one in ${count(1 / share)}`);
  const renew = () => {
    [lasts, begun] = [draw(), shown];
    const share = excited(energy, kelvin);
    const left = idle(share, stays, calms);
    const longest = slowest(share, stays, missed);
    write(arrive, rare(share));
    write(leave, rare(left));
    write(may, Number.isFinite(longest) ? moment(longest) : "No limit at this temperature");
    write(verdict, `${left <= missed ? "Yes" : "No"}: at most one in ${count(1 / missed)} may stay idle`);
  };
  const box = bench(
    "Rehearsed",
    `An excited tool cannot react. Each contact lasts ${moment(stays)}. The excitation energy and average time to recover need measurement.`,
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Mean time to lose excess energy", { least: -10, most: -3, step: 0.1, value: Math.log10(calms) }, (value) => moment((calms = 10 ** value)), () => renew()),
      slider("Energy to excite one tool", { least: 0, most: 1, step: 0.01, value: energy }, (value) => `${rounded((energy = value))} eV`, () => renew()),
      slider("Temperature", { least: 80, most: 600, step: 10, value: kelvin }, (value) => `${(kelvin = value)} K`, () => renew()),
    ),
    plot(chart, "Share of all tools still excited", "Time since arrival", `Both axes use logarithmic scales. The vertical line marks departure. The horizontal limit is one in ${count(1 / missed)}.`),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Excited when they arrive"), arrive),
      make("div", {}, make("dt", {}, "Still excited when they leave"), leave),
      make("div", {}, make("dt", {}, "Longest allowed mean recovery time"), may),
      make("div", {}, make("dt", {}, "Is that rare enough for a block?"), verdict),
    ),
  );
  renew();
  return box;
}

function crowd({ pen, width, height, colour }: Paper, lasts: number[], passed: number): void {
  const [each, rows] = [width / ROW, lasts.length / ROW];
  lasts.forEach((lasts, n) => {
    const [x, y] = [((n % ROW) + 0.5) * each, ((Math.floor(n / ROW) + 0.5) / rows) * height];
    const awake = lasts <= passed;
    pen.beginPath();
    pen.arc(x, y, (awake ? 0.28 : 0.36) * each, 0, 2 * Math.PI);
    pen.fillStyle = colour(awake ? "teal" : "coral");
    pen.fill();
    pen.strokeStyle = colour("outline");
    pen.lineWidth = 1;
    pen.stroke();
  });
}

/** Both scales in powers of ten. */
function decay({ pen, width, height, colour }: Paper, share: number, calms: number, stays: number, missed: number): void {
  const [left, right, top, bottom] = [64, width - 8, 10, height - 34];
  const [first, last] = [-10, -3];
  const [low, high] = [-12, 0];
  const across = (seconds: number) => left + ((Math.log10(seconds) - first) / (last - first)) * (right - left);
  const up = (part: number) => bottom - ((Math.max(low, Math.log10(part)) - low) / (high - low)) * (bottom - top);
  pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
  pen.textBaseline = "middle";
  pen.lineWidth = 1;
  for (const [power, name] of [[0, "all"], [-3, "1 in 10³"], [-6, "1 in 10⁶"], [-9, "1 in 10⁹"]] as const) {
    pen.strokeStyle = colour("line");
    pen.beginPath();
    pen.moveTo(left, up(10 ** power));
    pen.lineTo(right, up(10 ** power));
    pen.stroke();
    pen.fillStyle = colour("quiet");
    pen.textAlign = "right";
    pen.fillText(name, left - 6, up(10 ** power));
  }
  pen.textAlign = "center";
  for (const [power, name] of [[-9, "1 ns"], [-6, "1 µs"], [-3.3, "0.5 ms"]] as const) pen.fillText(name, across(10 ** power), bottom + 12);
  pen.fillText("Time since arrival", 0.5 * (left + right), bottom + 27);
  const dashed = (from: [number, number], to: [number, number]) => {
    pen.strokeStyle = colour("ink");
    pen.setLineDash([5, 4]);
    pen.beginPath();
    pen.moveTo(...from);
    pen.lineTo(...to);
    pen.stroke();
    pen.setLineDash([]);
  };
  dashed([left, up(missed)], [right, up(missed)]);
  dashed([across(stays), top], [across(stays), bottom]);
  pen.strokeStyle = colour("coral");
  pen.lineWidth = 2.5;
  pen.beginPath();
  for (let power = first; power <= last; power += 0.02) {
    const now = idle(share, 10 ** power, calms);
    pen.lineTo(across(10 ** power), up(now));
    if (Math.log10(now) < low) break;
  }
  pen.stroke();
  pen.fillStyle = colour("ink");
  pen.textAlign = "left";
  pen.fillText("Limit", left + 4, up(missed) + 10);
  pen.textAlign = "right";
  pen.fillText("They leave", across(stays) - 5, top + 8);
}
