// How many joints dirt spoils, and what it helps to open them and close them again.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, percent, quantity } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { clean, remaining, tries } from "./spots";

/** Joints side by side in the picture, and how long one closing is shown, s. */
const [ACROSS, DOWN] = [8, 5];
const SHOWN = 2.5;
/** How often the same joints are closed before new ones come. */
const ROUNDS = 5;

export function dirt({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "dirt")!.limit as { AtMost: number };
  let falls = 100;
  let edge = 0.1;

  const picture = moving("Joints from above. Those with a speck of dust between their faces are red", DOWN / ACROSS, (paper, seconds) => {
    const round = Math.floor(seconds / SHOWN);
    const batch = Math.floor(round / ROUNDS);
    const clean = joints(paper, falls * edge ** 2, batch, round % ROUNDS);
    write(says, `Sample after round ${1 + round % ROUNDS} — ${clean} of ${ACROSS * DOWN} clean. We clean and retry only dirty joints. Dots show fresh dust.`);
  });
  const says = make("small", {}, "");
  const [good, again, asked] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const share = clean(falls * edge ** 2);
    write(good, share > 0.995 ? "nearly all" : share < 0.005 ? "hardly any" : percent(share));
    const often = tries(falls * edge ** 2);
    write(again, often > 1e4 ? "more than ten thousand times" : often < 1.05 ? "once" : `${count(often)} times`);
    write(asked, falls <= limit.AtMost ? "Clean enough" : `Too dusty. Limit of ${quantity(limit.AtMost, limit.AtMost === 1 ? "speck per m²" : "specks per m²")}`);
  };
  const box = bench(
    "Rehearsed",
    "Dust falls randomly. We assume cleaning removes every speck before the next attempt. The dust level needs measurement.",
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Specks that land on a square metre", { least: -1, most: 3.5, step: 0.05, value: Math.log10(falls) }, (value) => count((falls = 10 ** value)), () => renew()),
      slider("Edge of a joint", { least: -3, most: 0, step: 0.05, value: Math.log10(edge) }, (value) => length((edge = 10 ** value)), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Chance of a clean first closure"), good),
      make("div", {}, make("dt", {}, "Mean attempts including the first"), again),
      make("div", {}, make("dt", {}, "For our largest joints"), asked),
    ),
  );
  renew();
  return box;
}

/** What has landed on each joint by its last closing. */
function joints({ pen, width, colour }: Paper, falls: number, batch: number, round: number): number {
  let clean = 0;
  const cell = width / ACROSS;
  const room = 0.08 * cell;
  for (let n = 0; n < ACROSS * DOWN; n++) {
    const specks = remaining(falls, `${batch}/${n}`, round);
    if (!specks.length) clean++;
    const [x, y] = [(n % ACROSS) * cell + room, Math.floor(n / ACROSS) * cell + room];
    const size = cell - 2 * room;
    pen.fillStyle = colour(specks.length ? "coral" : "teal");
    pen.fillRect(x, y, size, size);
    for (const [u, v] of specks) {
      const [at, radius] = [[x + size * (0.1 + 0.8 * u), y + size * (0.1 + 0.8 * v)] as const, 0.07 * size];
      pen.beginPath();
      pen.arc(...at, radius, 0, 2 * Math.PI);
      pen.fillStyle = colour("paper");
      pen.fill();
      pen.beginPath();
      pen.arc(...at, 0.3 * radius, 0, 2 * Math.PI);
      pen.fillStyle = colour("ink");
      pen.fill();
    }
  }
  return clean;
}
