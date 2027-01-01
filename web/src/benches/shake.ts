// How heat shakes a tool, and how often it then comes down beside its place.

import { make, write } from "../dom";
import { shaken, type Aim } from "../engine";
import { count, percent, rounded } from "../format";
import { bell } from "./bell";
import { bench, choice, moving, slider, type Paper } from "./bench";

/** Temperatures one can choose, K. */
const HEAT = { least: 4, most: 600 };
/** The picture shows so many tries a second, and so many at once. */
const TRIES = 60;
const SHOWN = 900;
/** Å: between places for carbon along a row of atoms, and between rows. */
const PLACES = 2.52;
const ROWS = 3.57;
/** Width of the picture, Å. */
const WIDE = 8.4;

/** Two numbers as a range, or one if they read the same. */
const between = (low: number, high: number) => [...new Set([low, high].map((value) => rounded(value)))].join(" to ");

export function shake({ tools, reach, allowed, pairs, steps }: Aim): HTMLElement {
  let tool = 0;
  let heat = 300;
  let off = reach * 1e10;
  let state = shaken(tool, off * 1e-10, heat);

  const picture = moving("Where a tool comes down on a row of atoms, seen from above", 0.72, (paper, seconds) => {
    surface(paper, state, off, seconds ? Math.floor(seconds * TRIES) : SHOWN);
  });
  const [far, often, good, basis] = [make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    state = shaken(tool, off * 1e-10, heat);
    const { trembles, miss } = state;
    write(far, `${between(trembles[1] * 1e10, trembles[0] * 1e10)} Å`);
    write(often, miss < 1e-15 ? "practically never" : `once in ${count(Number((1 / miss).toPrecision(2)))} tries`);
    // Every step for every pair has to go well.
    const whole = Math.exp(Math.log1p(-miss) * pairs * steps);
    write(good, `${whole > 0.995 ? "nearly all" : whole < 0.005 ? "hardly any" : percent(whole)}${miss <= allowed ? "" : ", too few"}`);
    const [soft, stiff] = tools[tool]!.axes;
    const method = tools[tool]!.basis.replace("from how it trembles in our molecular dynamics", "from vibration in a molecular dynamics simulation");
    write(basis, `${tools[tool]!.name} stiffness is ${between(soft, stiff)} N/m, ${method}.`);
  };
  const box = bench(
    "Computed",
    "The largest error a reaction can tolerate is unknown. A real mounting drum would also bend.",
    choice("Tool", tools.map(({ name }) => name), (index) => {
      tool = index;
      renew();
    }),
    picture,
    make("small", {}, "Dots mark simulated tip positions over the atoms. Dots outside the circle miss the target."),
    basis,
    make(
      "div.mixer.named",
      {},
      slider("Temperature", { ...HEAT, step: 2, value: heat }, (value) => `${(heat = value)} K`, () => renew()),
      slider("Assumed maximum tip error", { least: 0.3, most: off, step: 0.02, value: off }, (value) => `${rounded((off = value), 3)} Å`, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Typical thermal motion along each axis"), far),
      make("div", {}, make("dt", {}, "Chance of missing"), often),
      make("div", {}, make("dt", {}, "Blocks without an aiming miss, assuming independent tries"), good),
    ),
  );
  renew();
  return box;
}

/** Rows of atoms from above, the place where the pair belongs, and where the tool came down in the last tries. */
function surface({ pen, width, height, colour }: Paper, { trembles, turn }: ReturnType<typeof shaken>, off: number, tries: number): void {
  const scale = width / WIDE;
  const at = (x: number, y: number): [number, number] => [0.5 * width + x * scale, 0.5 * height - y * scale];
  const disc = (x: number, y: number, radius: number) => {
    pen.beginPath();
    pen.arc(...at(x, y), radius * scale, 0, 2 * Math.PI);
  };
  pen.lineWidth = 1;
  // Zigzag rows: places for pairs lie between two neighbours.
  for (const row of [-1, 0, 1]) {
    for (let k = -4; k <= 4; k++) {
      disc((k + 0.5) * 0.5 * PLACES, row * ROWS + (k % 2 ? 0.42 : -0.42), 0.76);
      pen.fillStyle = colour("line");
      pen.fill();
      pen.strokeStyle = colour("quiet");
      pen.stroke();
    }
  }
  const size = trembles.map((far) => far * 1e10) as [number, number];
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  for (let n = Math.max(0, tries - SHOWN); n < tries; n++) {
    const [soft, stiff] = bell(n);
    // The second direction is the stiffest one, which is turned.
    const [u, v] = [stiff * size[1], soft * size[0]];
    const [x, y] = [u * cos - v * sin, u * sin + v * cos];
    disc(x, y, 0.035);
    pen.fillStyle = colour(Math.hypot(x, y) > off ? "coral" : "teal");
    pen.fill();
  }
  disc(0, 0, off);
  pen.lineWidth = 2;
  pen.strokeStyle = colour("ink");
  pen.stroke();
}
