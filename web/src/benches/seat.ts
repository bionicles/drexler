// Parts with ridges that fall into grooves: how exactly an arm has to let go of them, and how exactly they end up.

import { make, write } from "../dom";
import type { Facts } from "../engine";
import { length, moment, percent } from "../format";
import { bell } from "./bell";
import { bench, moving, slider, type Paper } from "./bench";
import { found, rests, shifted, takes, type Key } from "./sliding_in";

/** One part takes so long in the picture, s: it falls, slides, rests and is taken away. */
const [FALL, SLIDE, REST] = [0.5, 0.9, 1];
const TURN = FALL + SLIDE + REST;

export function seat({ questions }: Facts): HTMLElement {
  const limit = questions.find(({ id }) => id === "seating")!.limit as { AtMost: number };
  let key: Key = { half: 50e-6, steep: 55, rubs: 0.3 };
  let spread = 20e-6;
  let speck = 0.3e-6;

  const picture = moving("A part with a ridge falls beside its groove, and slides into it", 0.62, (paper, seconds) => {
    const turn = Math.floor(seconds / TURN);
    // Those who want no movement see one on its way.
    const off = seconds ? bell(turn + 1)[0] * spread : 0.6 * key.half;
    part(paper, key, off, seconds ? seconds % TURN : FALL);
  });
  const [good, quick, exact, enough] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const renew = () => {
    const share = found(key, spread);
    const hangs = rests(key, 0.5 * key.half) !== "place";
    write(good, hangs ? "None: they rub too hard, and stay on the slope" : share > 0.9999 ? "nearly all" : percent(share));
    write(quick, hangs ? "for ever" : moment(takes(key, spread)));
    write(exact, length(shifted(key, speck)));
    write(enough, `${!hangs && shifted(key, speck) <= limit.AtMost ? "Yes" : "No"}: it takes ${length(limit.AtMost)}`);
  };
  const box = bench(
    "Rehearsed",
    "How hard real faces rub, and what lies between them, is what the experiment would find out. Here you choose it.",
    picture,
    make(
      "div.mixer.named",
      {},
      slider("The arm lets go beside the place by about", { least: 1, most: 60, step: 1, value: 1e6 * spread }, (value) => length((spread = value / 1e6)), () => renew()),
      slider("The sides are as steep as", { least: 15, most: 75, step: 1, value: key.steep }, (value) => `${(key = { ...key, steep: value }).steep} degrees`, () => renew()),
      slider("To slide, a face needs, of what presses on it", { least: 0.02, most: 1.2, step: 0.02, value: key.rubs }, (value) => percent((key = { ...key, rubs: value }).rubs), () => renew()),
      slider("What lies between the faces is as large as", { least: -8, most: -5, step: 0.05, value: Math.log10(speck) }, (value) => length((speck = 10 ** value)), () => renew()),
    ),
    make(
      "dl.figures",
      { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Parts that find their place"), good),
      make("div", {}, make("dt", {}, "They slide for"), quick),
      make("div", {}, make("dt", {}, "In the end, they are off by"), exact),
      make("div", {}, make("dt", {}, "Is that exact enough?"), enough),
    ),
  );
  renew();
  return box;
}

/** The lower part with its groove, and the upper one so many seconds after it was let go of. The picture is as wide as five grooves. */
function part({ pen, width, height, colour }: Paper, key: Key, off: number, since: number): void {
  const half = 0.1 * width;
  const deep = Math.min(half * Math.tan((key.steep * Math.PI) / 180), 0.26 * height);
  const [middle, face, block] = [0.5 * width, 0.66 * height, 0.24 * height];
  const ends = rests(key, off);
  const slides = Math.min(1, Math.max(0, (since - FALL) / SLIDE));
  const beside = (off / key.half) * half * (ends === "place" ? 1 - slides ** 2 : 1);
  // The ridge touches a slope, or lies on top.
  const lies = deep * Math.min(1, Math.abs(beside) / half);
  const falls = Math.max(0, 1 - (since / FALL) ** 2);
  const gone = Math.max(0, (since - TURN + 0.25) / 0.25);
  const up = lies + falls * 0.2 * height;
  pen.lineWidth = 1.5;
  pen.lineJoin = "round";
  pen.strokeStyle = colour("outline");
  const draw = (x: number, y: number, side: 1 | -1, name: "teal" | "mustard" | "coral") => {
    pen.beginPath();
    pen.moveTo(x - 0.4 * width, y);
    pen.lineTo(x - half, y);
    pen.lineTo(x, y + deep);
    pen.lineTo(x + half, y);
    pen.lineTo(x + 0.4 * width, y);
    pen.lineTo(x + 0.4 * width, y + side * block);
    pen.lineTo(x - 0.4 * width, y + side * block);
    pen.closePath();
    pen.fillStyle = colour(name);
    pen.fill();
    pen.stroke();
  };
  draw(middle, face, 1, "mustard");
  pen.globalAlpha = 1 - gone;
  draw(middle + beside, face - up, -1, ends === "place" || since < FALL ? "teal" : "coral");
  pen.globalAlpha = 1;
}
