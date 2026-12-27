// How heat shakes a tool, and how often it then comes down beside its place.

import { make, write } from "../dom";
import { shaken, type Aim } from "../engine";
import { count, percent, rounded } from "../format";
import { bell } from "./bell";
import { bench, choice, moving, type Paper } from "./bench";

/** Temperatures one can choose, K. The usual one is that of a room. */
const HEAT = { least: 4, most: 600, usual: 300 };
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
  let heat = HEAT.usual;
  let off = reach * 1e10;
  let state = shaken(tool, off * 1e-10, heat);

  const picture = moving("Where a tool comes down on a row of atoms, seen from above", 0.72, (paper, seconds) => {
    surface(paper, state, off, seconds ? Math.floor(seconds * TRIES) : SHOWN);
  });
  const slider = (name: string, min: number, max: number, step: number, value: number, chosen: (value: number) => string) => {
    const input = make("input", { type: "range", min: `${min}`, max: `${max}`, step: `${step}`, value: `${value}`, "aria-label": name }) as HTMLInputElement;
    const said = make("output", {});
    const tell = () => {
      const text = chosen(Number(input.value));
      write(said, text);
      input.setAttribute("aria-valuetext", text);
    };
    input.addEventListener("input", () => {
      tell();
      renew();
    });
    tell();
    return make("label", {}, make("span", {}, name), input, said);
  };
  const [far, often, good, basis] = [make("dd", {}), make("dd", {}), make("dd", {}), make("small", {})];
  const renew = () => {
    state = shaken(tool, off * 1e-10, heat);
    const { trembles, miss } = state;
    write(far, `${between(trembles[1] * 1e10, trembles[0] * 1e10)} Å`);
    write(often, miss < 1e-15 ? "practically never" : `once in ${count(Number((1 / miss).toPrecision(2)))} tries`);
    // Every step for every pair has to go well.
    const whole = Math.exp(-miss * pairs * steps);
    write(good, `${whole > 0.995 ? "nearly all" : whole < 0.005 ? "hardly any" : percent(whole)}${miss <= allowed ? "" : ", too few"}`);
    const [soft, stiff] = tools[tool]!.axes;
    write(basis, `${tools[tool]!.name}: ${between(soft, stiff)} newtons per metre, ${tools[tool]!.basis}.`);
  };
  const box = bench(
    "Computed",
    "How far a tool may be off before a pair goes wrong is still open, so you can choose it here. And a real tool hangs on a drum that bends a little, too.",
    choice("Tool", tools.map(({ name }) => name), (index) => {
      tool = index;
      renew();
    }),
    picture,
    basis,
    make(
      "div.mixer.named",
      {},
      slider("Temperature", HEAT.least, HEAT.most, 2, heat, (value) => `${(heat = value)} K`),
      slider("It may be off by", 0.3, off, 0.02, off, (value) => `${rounded((off = value), 3)} Å`),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Heat shakes it by"), far),
      make("div", {}, make("dt", {}, "It misses"), often),
      make("div", {}, make("dt", {}, "Blocks without a miss"), good),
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
