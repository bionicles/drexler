// The ends of two blocks beside each other, seen along their rows of atoms: upright, or leaning out and back. Which hydrogens have
// no room?

import { make, write } from "../dom";
import { length, percent } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { crowded, depth, hydrogens, REACH, reaches } from "./notches";
import { CUBE, LAYER } from "./ridges";

/** Layers that are in sight, and the most that an end may lean out for. */
const TALL = 17;
const MOST = 8;
/** From the last row of one block to the first of the next, in half rows: there is room for their hydrogens. */
const APART = 5;

export function sides(): HTMLElement {
  let leans = 4;
  const picture = moving("The ends of two blocks, with their rows of atoms seen from the end. Hydrogens that have no room are red", 0.72, (paper) =>
    scene(paper, leans),
  );
  const [none, deep] = [make("dd", {}), make("dd", {})];
  const renew = () => {
    write(none, percent(crowded(leans)));
    write(deep, length(depth(leans)));
  };
  const box = bench(
    "Computed",
    "This counts bonds and measures how far atoms are apart in a crystal where none has moved. How the steps at such an end go has only been tried without heat, with a learned force field.",
    picture,
    make(
      "small",
      {},
      "Blue-green and yellow: carbon of two blocks. Grey: their hydrogens. Red: two hydrogens of the same block that want the same place, 0.07 nanometres apart. There, the atoms have to bond to each other instead.",
    ),
    make(
      "div.mixer.named",
      {},
      slider("Layers that it leans out, and then back", { least: 1, most: MOST, step: 1, value: leans }, (value) => ((leans = value) === 1 ? "1: it is upright" : String(value)), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Hydrogens at the end that have no room"), none),
      make("div", {}, make("dt", {}, "The notches are deep"), deep),
    ),
  );
  renew();
  return box;
}

function scene({ pen, width, height, colour }: Paper, leans: number): void {
  const flat = LAYER / (CUBE / 2);
  const scale = height / ((TALL - 1) * flat);
  // The other block's end is the same after half a turn about a line between the two, which stays in the middle of the picture.
  const across = leans + APART;
  const at = (place: number, layer: number, turned: boolean): [number, number] => {
    const [x, y] = turned ? [across - place, leans - layer] : [place, layer];
    return [0.5 * width + (x - 0.5 * across) * scale, 0.5 * height - (y - 0.5 * leans) * flat * scale];
  };
  const ball = ([x, y]: [number, number], radius: number, name: Parameters<Paper["colour"]>[0]) => {
    pen.beginPath();
    pen.arc(x, y, radius * scale, 0, 2 * Math.PI);
    pen.fillStyle = colour(name);
    pen.fill();
    pen.stroke();
  };
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1;
  const [from, to] = [Math.floor(0.5 * (leans - TALL)) - 1, Math.ceil(0.5 * (leans + TALL)) + 1];
  const last = 0.5 * across - 0.5 * (width / scale) - 1;
  for (const turned of [false, true]) {
    for (const { layer, row, points, meets } of hydrogens(leans, from, to)) {
      ball(at(row + 0.25 + REACH[0], layer + points * REACH[1], turned), 0.2, meets ? "coral" : "quiet");
    }
    for (let layer = from; layer < to; layer++) {
      for (let row = reaches(layer, leans); row > last; row -= 2) {
        for (const side of [-1, 1]) ball(at(row + 0.25 * side, layer, turned), 0.42, turned ? "mustard" : "teal");
      }
    }
  }
}
