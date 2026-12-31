// How many joints dirt spoils, and what it helps to open them and close them again.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, length, percent, quantity } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { clean, landed, tries } from "./spots";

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
    write(says, SAYS[round % ROUNDS]!);
    joints(paper, falls * edge ** 2, batch, round % ROUNDS);
  });
  const says = make("small", {}, "");
  const [good, again, asked] = [make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const share = clean(falls * edge ** 2);
    write(good, share > 0.995 ? "nearly all" : share < 0.005 ? "hardly any" : percent(share));
    const often = tries(falls * edge ** 2);
    write(again, often > 1e4 ? "more than ten thousand times" : often < 1.05 ? "once" : `${count(often)} times`);
    write(asked, falls <= limit.AtMost ? "Clean enough" : `Too dirty: ${quantity(limit.AtMost, "per m²")} would do`);
  };
  const box = bench(
    "Rehearsed",
    "How much falls in a sealed chamber is what the experiment would find out. Here you choose it. Dust falls anywhere by chance, and whoever opens a joint may blow it clean, which these sums assume.",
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
      make("div", {}, make("dt", {}, "Joints without a speck"), good),
      make("div", {}, make("dt", {}, "Until a joint is clean, one closes it on average"), again),
      make("div", {}, make("dt", {}, "For our largest joints"), asked),
    ),
  );
  renew();
  return box;
}

const SAYS = [
  "All joints are closed for the first time. Where a speck lies, the faces do not bond around it.",
  ...["second", "third", "fourth", "fifth"].map((time) => `Those with a speck were opened, cleaned and closed for the ${time} time.`),
];

/** What has landed on each joint by its last closing. */
function joints({ pen, width, colour }: Paper, falls: number, batch: number, round: number): void {
  const cell = width / ACROSS;
  const room = 0.08 * cell;
  for (let n = 0; n < ACROSS * DOWN; n++) {
    // Whoever is clean stays closed.
    let specks = landed(falls, `${batch}/${n}/0`);
    for (let k = 1; k <= round && specks.length; k++) specks = landed(falls, `${batch}/${n}/${k}`);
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
}
