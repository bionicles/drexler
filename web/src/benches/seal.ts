// A well in a flat face with a lid pressed on it: does gas creep in between the faces? A thin membrane tells.

import { make, write } from "../dom";
import { duration, length, moment } from "../format";
import { bench, choice, moving, slider, type Paper } from "./bench";
import { activated, bulges, creeps, fills, type Gas, type Seal } from "./creeping";

const GASES: Gas[] = [
  { name: "Helium", weighs: 4.0026, thick: 0.26e-9 },
  { name: "Argon", weighs: 39.948, thick: 0.34e-9 },
  { name: "Acetylene", weighs: 26.04, thick: 0.33e-9 },
];
/** The pressure outside, Pa. */
const OUTSIDE = 1e5;
/** The picture shows three such times in so many seconds, and begins again after a rest. */
const SHOWS = 6;
const RESTS = 1.5;
/** Particles of gas in the picture. */
const PARTICLES = 60;

export function seal(barriers: [number, number][]): HTMLElement {
  let gas = GASES[0]!;
  let faces: Seal = { gap: 0.4e-9, wide: 1e-6 };

  /** How full the well is, 0–1. */
  const full = (seconds: number) => {
    if (!creeps(gas, faces)) return 0;
    return 1 - Math.exp(-3 * Math.min(1, (seconds % (SHOWS + RESTS)) / SHOWS));
  };
  const picture = moving("A well below a thin membrane. Gas creeps in between two faces, and the membrane bulges", 0.5, (paper, seconds) => well(paper, seconds ? full(seconds) : 0.6, seconds));
  const slow = make("dd", {});
  const [long, high, enough] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const time = fills(gas, faces);
    const gated = gas === GASES[2] ? activated(time, faces.gap, barriers) : undefined;
    write(slow, gated === undefined ? "No barrier estimate here" : `${gated.toExponential(2)} s`);
    write(long, Number.isFinite(time) ? (time < 1 ? moment(time) : duration(time)) : "Never: there is no room for it");
    write(high, Number.isFinite(time) ? length(bulges(OUTSIDE)) : "Not at all");
    write(enough, Number.isFinite(time) ? `Take readings less than ${time < 1 ? moment(time) : duration(time)} apart.` : "No flow through this gap");
  };
  const box = bench(
    "Rehearsed",
    "The test would measure the gap and check for leaks where the surface is uneven.",
    choice("Outside gas at one bar", GASES.map(({ name }) => name), (index) => {
      gas = GASES[index]!;
      renew();
    }),
    picture,
    make("small", {}, "The animation shows the open path. The gap is between planes of surface hydrogen. For acetylene we also try half the calculated entry barrier."),
    make(
      "div.mixer.named",
      {},
      slider("Gap between the surfaces", { least: 0.2, most: 2, step: 0.02, value: faces.gap * 1e9 }, (value) => length((faces = { ...faces, gap: value * 1e-9 }).gap), () => renew()),
      slider("Width of contact around the well", { least: -7, most: -5, step: 0.05, value: Math.log10(faces.wide) }, (value) => length((faces = { ...faces, wide: 10 ** value }).wide), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Open path, time to two thirds full"), long),
      make("div", {}, make("dt", {}, "With an entry barrier"), slow),
      make("div", {}, make("dt", {}, "Final membrane displacement"), high),
      make("div", {}, make("dt", {}, "How fast must we sample the rise?"), enough),
    ),
  );
  renew();
  return box;
}

function well({ pen, width, height, colour }: Paper, full: number, seconds: number): void {
  const [left, right] = [0.34 * width, 0.66 * width];
  const [top, face, floor] = [0.36 * height, 0.56 * height, 0.8 * height];
  const gap = 5;
  // Gas is all around, and as dense in the well as it has become there.
  pen.fillStyle = colour("coral");
  for (let n = 0; n < PARTICLES; n++) {
    const [u, v] = [(n * 0.7548777 + 0.05 * seconds * (1 + (n % 5))) % 1, (n * 0.5698403 + 0.04 * seconds * (1 + (n % 3))) % 1];
    const inside = n < 0.3 * PARTICLES;
    if (inside && n >= 0.3 * PARTICLES * full) continue;
    const side = n % 2 ? 0.02 : 0.86;
    const [x, y] = inside ? [left + 6 + u * (right - left - 12), top + 8 + v * (floor - top - 16)] : [(side + 0.12 * u) * width, (0.04 + 0.92 * v) * height];
    pen.beginPath();
    pen.arc(x, y, 3, 0, 2 * Math.PI);
    pen.fill();
  }
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  pen.lineJoin = "round";
  const [near, far] = [0.17 * width, 0.83 * width];
  const shape = (name: "teal" | "mustard", points: [number, number][]) => {
    pen.beginPath();
    for (const point of points) pen.lineTo(...point);
    pen.closePath();
    pen.fillStyle = colour(name);
    pen.fill();
    pen.stroke();
  };
  shape("mustard", [[near, face], [left, face], [left, floor], [right, floor], [right, face], [far, face], [far, 0.96 * height], [near, 0.96 * height]]);
  for (const [from, to] of [[near, left], [right, far]] as const) shape("teal", [[from, top], [to, top], [to, face - gap], [from, face - gap]]);
  // The membrane over the hole in the lid.
  pen.strokeStyle = colour("ink");
  pen.lineWidth = 3;
  pen.beginPath();
  pen.moveTo(left - 8, top - 1.5);
  pen.lineTo(left, top - 1.5);
  pen.quadraticCurveTo(0.5 * width, top - 1.5 - 0.5 * height * Math.cbrt(full), right, top - 1.5);
  pen.lineTo(right + 8, top - 1.5);
  pen.stroke();
}
