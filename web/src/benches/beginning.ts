// How a block begins: on ridges of a rail, layer by layer, until they meet. In the end, it is torn off.

import { make, write } from "../dom";
import { calm } from "../calm";
import { count, length, quantity } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { bonds, BREAKS, CUBE, feet, full, LAYER, PERIOD, type Ridges, rows } from "./ridges";

/** Seconds for each layer, to look at the finished piece, to lift it off, and before it begins again. */
const EACH = 0.45;
const LOOK = 1.2;
const LIFT = 2;
/** Layers of the rail that are shown, and layers above the first full one. */
const RAIL = 3;
const MORE = 3;
/** The block of a mill: along its rows and across them, m. */
const BLOCK = [29.96e-9, 13.62e-9] as const;

export function beginning(): HTMLElement {
  let ridges: Ridges = { apart: 8, count: 4 };
  let since = 0;
  let now = 0;

  const picture = moving("Rows of atoms from their ends. The rail is below, and the block grows on its ridges", 0.48, (paper, seconds) => {
    now = seconds;
    const last = full(ridges) + MORE;
    const grows = last * EACH;
    const turn = calm.matches ? 0.55 * grows : (seconds - since) % (grows + LOOK + LIFT + 0.6);
    const lifted = Math.max(0, Math.min(1, (turn - grows - LOOK) / LIFT));
    scene(paper, ridges, Math.min(last, turn / EACH), lifted, last);
    write(says, lifted > 0 ? "It tears where the block has only one bond for each pair." : turn < grows ? `Layer ${Math.max(1, Math.ceil(Math.min(last, turn / EACH)))}` : "The ridges have joined. Growth can continue across the whole surface.");
  });
  const says = make("small", {}, "");
  const [closes, holds, force, share] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    since = now;
    const here = full(ridges);
    // Over the whole width of a real block.
    const ridgesOfAll = BLOCK[1] / ((ridges.apart * CUBE) / 2);
    const all = ridgesOfAll * (BLOCK[0] / PERIOD);
    write(closes, `${here - 1} layers, or ${length((here - 1) * LAYER)}`);
    write(holds, count(all));
    write(force, quantity(all * BREAKS, "N"));
    write(share, `1 in ${count(bonds(ridges, here + 2) / bonds(ridges, 1))}`);
  };
  const box = bench(
    "Computed",
    "We checked the bonds atom by atom and simulated where the block tears. At the growing edge, each pair starts with one bond and then joins the row. We tested that step only without heat, using an approximate model.",
    picture,
    says,
    make("small", {}, "The yellow rail supports the block. Blue-green pairs have two bonds below them. Red pairs have one. Small grey dots are hydrogen."),
    make(
      "div.mixer.named",
      {},
      slider("Ridge spacing", { least: 4, most: 16, step: 2, value: ridges.apart }, (value) => {
        ridges = { apart: value, count: value > 10 ? 2 : value > 6 ? 3 : 4 };
        return length((value * CUBE) / 2);
      }, () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "The face is full after"), closes),
      make("div", {}, make("dt", {}, "Bonds that hold a whole block"), holds),
      make("div", {}, make("dt", {}, "Force to break all bonds at once"), force),
      make("div", {}, make("dt", {}, "Rail bonds as a fraction of bonds across a full layer"), share),
    ),
  );
  renew();
  return box;
}

/** Rows seen from their ends: two atoms each, one in front of the other. */
function scene({ pen, width, height, colour }: Paper, ridges: Ridges, grown: number, lifted: number, last: number): void {
  const across = [...rows(ridges, last), ...rows(ridges, last - 1)];
  const [low, high] = [Math.min(...across) - 1.4, Math.max(...across) + 1.4];
  const flat = LAYER / (CUBE / 2);
  const scale = Math.min(width / (high - low), (0.96 * height) / ((last + RAIL + 2.6) * flat));
  const gap = 1.6 * lifted * lifted * (3 - 2 * lifted);
  const at = (place: number, layer: number): [number, number] => [
    0.5 * width + (place - 0.5 * (low + high)) * scale,
    0.5 * (height + (grown - RAIL + 1) * flat * scale + gap * scale) - (layer + RAIL + 0.5) * flat * scale - (layer > 0 ? gap * scale : 0),
  ];
  const ball = ([x, y]: [number, number], radius: number, fill: string) => {
    pen.beginPath();
    pen.arc(x, y, radius * scale, 0, 2 * Math.PI);
    pen.fillStyle = fill;
    pen.fill();
    pen.stroke();
  };
  pen.strokeStyle = colour("outline");
  for (let layer = -RAIL; layer <= Math.ceil(grown); layer++) {
    // The next layer comes down from above.
    const falls = layer > 0 && layer > grown ? layer - grown : 0;
    if (layer > last || falls >= 1) continue;
    const here = rows(ridges, layer);
    const [below, above] = [rows(ridges, layer - 1), rows(ridges, layer + 1)];
    pen.globalAlpha = 1 - falls;
    for (const row of here) {
      const stands = layer <= 0 ? 2 : feet(ridges, layer, row);
      for (const side of [-1, 1]) {
        const place = row + 0.25 * side;
        pen.lineWidth = 1;
        // Where there is no neighbour below, or none will come above, a hydrogen stays.
        if (layer > 0 && !below.includes(row + side)) ball(at(place + 0.36 * side, layer - 0.5 + 0.9 * falls), 0.17, colour("quiet"));
        if (layer < 0 && !above.includes(row + side)) ball(at(place + 0.36 * side, layer + 0.5), 0.17, colour("quiet"));
        ball(at(place, layer + 0.9 * falls), 0.42, colour(layer <= 0 ? "mustard" : stands === 2 ? "teal" : "coral"));
      }
    }
  }
  pen.globalAlpha = 1;
}
