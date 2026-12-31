// A chamber the size of a matchbox: four arms put 27 parts together, up to 55 times a second, again and again.

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, duration, quantity } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { ARMS, PARTS, tells, tugs, well } from "./rounds";

/** Parts a second in the picture, and seconds for which the finished block is shown. */
const SHOWN = 4;
const RESTS = 1.5;
const ROUND = PARTS / SHOWN + RESTS;
/** What the parts are: silicon, five millimetres long, carried over four centimetres. */
const [DENSITY, SIZE, WAY] = [2330, 5e-3, 0.04];
const ROUNDS = 1e5;
/** Where hands fetch their parts, in lengths of a part from the middle of the block: left and right, front and back. */
const SHELVES = [
  [-3.4, -1.6],
  [3.4, -1.6],
  [-3.4, 1.6],
  [3.4, 1.6],
] as const;

export function chamber({ questions }: Facts): HTMLElement {
  const grip = (questions.find(({ id }) => id === "grip")!.limit as { AtLeast: number }).AtLeast;
  let [rate, one] = [55, 1e5];
  // Rounds since the last change, and those with a mistake in them.
  let [rounds, bad] = [0, 0];
  let since = 0;
  let wrong = -1;
  let turn = -1;

  const picture = moving("Four arms put 27 cubes together to a larger one", 0.8, (paper, seconds) => {
    const now = Math.floor(seconds / ROUND);
    if (now !== turn) {
      turn = now;
      // While one watches a single round, the chamber does as many as it can.
      const passed = seconds ? Math.max(1, Math.round((ROUND * rate) / PARTS)) : 0;
      let fails = 0;
      for (let n = 0; n < passed; n++) fails += Number(Math.random() > well(one));
      [rounds, bad] = [Math.min(ROUNDS, rounds + passed), bad + fails];
      wrong = fails ? Math.floor(Math.random() * PARTS) : -1;
      since = seconds;
      tell();
    }
    build(paper, calm.matches ? 17.4 : Math.min(PARTS + 1, (seconds - since) * SHOWN), wrong);
  });
  const says = make("small", {}, "");
  const tell = () => write(says, `${count(rounds)} rounds so far, ${count(bad)} of them with a mistake. The picture shows one of them, much slowed down.`);
  const [pull, takes, good, learned] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    [rounds, bad] = [0, 0];
    tell();
    const tug = tugs(rate, WAY, SIZE, DENSITY);
    write(pull, `${quantity(tug, "Pa")}${tug > grip ? ": more than in the factory" : ""}`);
    write(takes, duration((ROUNDS * PARTS) / rate));
    write(good, well(one) ** ROUNDS > 0.5 ? "probably all" : `${count(ROUNDS * well(one))}`);
    write(learned, `at most one part in ${count(tells(ROUNDS))} goes wrong`);
  };
  const box = bench(
    "Rehearsed",
    "How often a part goes wrong is what the experiment would find out. Here you choose it. The parts are cubes here, and arms and grips are only sketched.",
    picture,
    says,
    make(
      "div.mixer.named",
      {},
      slider("Parts put in place every second", { least: 4, most: 200, step: 1, value: rate }, (value) => String((rate = value)), () => renew()),
      slider("Of the parts, one goes wrong in", { least: 1, most: 8, step: 0.1, value: Math.log10(one) }, (value) => count((one = 10 ** value)), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "A part pulls at its hand with up to"), pull),
      make("div", {}, make("dt", {}, `${count(ROUNDS)} rounds take`), takes),
      make("div", {}, make("dt", {}, "Of those, so many would go well"), good),
      make("div", {}, make("dt", {}, "If all go well, one can say:"), learned),
    ),
  );
  renew();
  return box;
}

/** Without a jerk from 0 to 1. */
const glide = (share: number) => share ** 3 * (10 - 15 * share + 6 * share ** 2);

/** The block after so many parts, seen from above at an angle, and the arms at work on the next ones. */
function build({ pen, width, height, colour }: Paper, done: number, wrong: number): void {
  const each = Math.min(width / 12.5, height / 10);
  const [x, y] = [0.5 * width, 0.66 * height];
  // Along the floor to the right and to the front, and up.
  const point = (right: number, front: number, up: number): [number, number] => [x + each * (right - 0.45 * front), y + each * (0.42 * front - up)];
  pen.lineJoin = "round";
  pen.strokeStyle = colour("outline");
  const side = (fill: string, light: number, ...corners: [number, number][]) => {
    pen.beginPath();
    for (const corner of corners) pen.lineTo(...corner);
    pen.closePath();
    pen.fillStyle = fill;
    pen.fill();
    // Sides that face away from the light are darker.
    pen.globalAlpha = light;
    pen.fillStyle = colour("outline");
    pen.fill();
    pen.globalAlpha = 1;
    pen.stroke();
  };
  const cube = (right: number, front: number, up: number, fill: string) => {
    pen.lineWidth = 1;
    const at = (a: number, b: number, c: number) => point(right + a - 0.5, front + b - 0.5, up + c);
    side(fill, 0.08, at(0, 1, 0), at(1, 1, 0), at(1, 1, 1), at(0, 1, 1));
    side(fill, 0.3, at(1, 0, 0), at(1, 1, 0), at(1, 1, 1), at(1, 0, 1));
    side(fill, 0, at(0, 0, 1), at(1, 0, 1), at(1, 1, 1), at(0, 1, 1));
  };
  // The floor and the shelves.
  pen.lineWidth = 1.5;
  side(colour("line"), 0, point(-4.6, -2.6, 0), point(4.6, -2.6, 0), point(4.6, 2.8, 0), point(-4.6, 2.8, 0));
  const goal = (n: number): [number, number, number] => [(n % 3) - 1, (Math.floor(n / 3) % 3) - 1, Math.floor(n / 9)];
  const colourOf = (n: number) => colour(n === wrong ? "coral" : "teal");
  const hands: { right: number; front: number; up: number; part: number | undefined; arm: number }[] = [];
  // Each arm works on every fourth part, and they follow each other.
  for (let arm = 0; arm < ARMS; arm++) {
    const next = ARMS * Math.ceil((done - arm) / ARMS) + arm;
    const [right, front] = SHELVES[arm]!;
    // It takes the time of four parts: there with the part, and back without.
    const share = 1 - (next - done) / ARMS;
    const out = Math.min(1, 2 * share);
    const back = Math.max(0, 2 * share - 1);
    const carries = next < PARTS && back > 0;
    // The way with the part ends when its turn is over.
    const target = goal(Math.min(PARTS - 1, carries || back > 0 ? next : Math.max(0, next - ARMS)));
    const near = back > 0 ? glide(back) : next - ARMS < 0 || done > PARTS + ARMS ? 0 : 1 - glide(out);
    hands.push({
      right: right + near * (target[0] - right),
      front: front + near * (target[1] - front),
      up: 0.05 + near * (target[2] - 0.05) + 2.2 * Math.sin(Math.PI * near) * 0.9,
      part: carries ? next : undefined,
      arm,
    });
  }
  const cubes = Array.from({ length: PARTS }, (_, n) => n).filter((n) => n <= done);
  // From the back to the front, and from below to above.
  const drawn = [
    ...cubes.map((n) => ({ place: goal(n), fill: colourOf(n) })),
    ...hands.filter(({ part }) => part !== undefined).map(({ right, front, up, part }) => ({ place: [right, front, up] as [number, number, number], fill: colourOf(part!) })),
  ].sort((a, b) => a.place[1] - b.place[1] || a.place[2] - b.place[2] || a.place[0] - b.place[0]);
  for (const { place, fill } of drawn) cube(...place, fill);
  // Arms hang from the ceiling, one at each corner.
  for (const { right, front, up, arm } of hands) {
    const [a, b] = SHELVES[arm]!;
    const from = point(0.95 * a, 1.2 * b, 5.6);
    const hand = point(right, front, up + 1);
    // Both halves of an arm are equally long, so the elbow moves outwards when the hand comes closer.
    const [across, down] = [hand[0] - from[0], hand[1] - from[1]];
    const far = Math.hypot(across, down);
    const out = Math.sqrt(Math.max(0, (3.4 * each) ** 2 - (0.5 * far) ** 2)) / far;
    const elbow: [number, number] = [0.5 * (from[0] + hand[0]) + Math.sign(a) * out * Math.abs(down), 0.5 * (from[1] + hand[1]) - Math.sign(a) * out * across * Math.sign(down)];
    for (const [line, name] of [[9, "outline"], [6.5, "mustard"]] as const) {
      pen.strokeStyle = colour(name);
      pen.lineWidth = line;
      pen.beginPath();
      pen.moveTo(...from);
      pen.lineTo(...elbow);
      pen.lineTo(hand[0], hand[1] - 4);
      pen.stroke();
    }
    pen.strokeStyle = colour("outline");
    pen.lineWidth = 1.2;
    pen.fillStyle = colour("quiet");
    pen.fillRect(hand[0] - 0.32 * each, hand[1] - 6, 0.64 * each, 6);
    pen.strokeRect(hand[0] - 0.32 * each, hand[1] - 6, 0.64 * each, 6);
    for (const [x, y] of [from, elbow]) {
      pen.beginPath();
      pen.arc(x, y, 7, 0, 2 * Math.PI);
      pen.fill();
      pen.stroke();
    }
  }
}
