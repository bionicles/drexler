// A pocket that catches acetylene out of a gas. Every molecule is simulated here, while one watches.

import { calm } from "../calm";
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, moment, percent, rounded } from "../format";
import { bench, moving, slider, type Paper } from "./bench";
import { Gas, KINDS } from "./gas";

/** The box, nm, and how many molecules there are in it. */
const [WIDE, HIGH, MANY] = [6, 4, 26];
/** Steps for each picture. */
const STEPS = 60;

export function inlet({ paints }: Facts): HTMLElement {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = (name: string) => paints.find((paint) => paint.name === name)![dark.matches ? "dark" : "light"];
  let setting = { kelvin: 300, holds: 0.2 };
  let dirt = 3;
  let gas = new Gas(WIDE, HIGH, MANY, dirt);

  const picture = moving("Molecules of a gas above a face with one pocket in it", HIGH / WIDE + 0.12, (paper, seconds) => {
    // Whoever wants no movement sees one moment, some time after the beginning.
    if (seconds) gas.run(STEPS, setting);
    else if (calm.matches && !gas.time) gas.run(20_000, setting);
    scene(paper, gas, paint);
    tell();
  });
  const says = make("small", {}, "");
  const [full, dirty, empty, leaves] = [make("dd", {}), make("dd", {}), make("dd", {}), make("dd", {})];
  const tell = () => {
    const share = (time: number) => (gas.time ? percent(time / gas.time) : "0 %");
    write(says, `${count(gas.time)} picoseconds so far. It runs ${count(1e12 / (STEPS * 60 * 0.005))} times slower than in nature.`);
    write(full, share(gas.held[0]!));
    write(dirty, share(gas.held[1]!));
    write(empty, share(gas.time - gas.held[0]! - gas.held[1]!));
  };
  const anew = () => {
    gas = new Gas(WIDE, HIGH, MANY, dirt);
    // It tries to leave about a million million times a second.
    write(leaves, moment(1e-12 * Math.exp(setting.holds / (8.617333e-5 * setting.kelvin))));
    tell();
  };
  const box = bench(
    "Computed",
    "This gas is some hundred times denser than that in the factory, so that there is something to see, and its molecules are round. The experiment would take a real pocket, atom by atom, with a roller that closes it.",
    picture,
    says,
    make("small", {}, "Blue-green: acetylene. Red: larger molecules of dirt, which do not fit so well."),
    make(
      "div.mixer.named",
      {},
      slider("The pocket holds acetylene with", { least: 0.02, most: 0.5, step: 0.01, value: setting.holds }, (value) => `${rounded((setting = { ...setting, holds: value }).holds)} eV`, () => anew()),
      slider("Temperature", { least: 100, most: 900, step: 10, value: setting.kelvin }, (value) => `${(setting = { ...setting, kelvin: value }).kelvin} K`, () => anew()),
      slider("Of the molecules, so many are dirt", { least: 0, most: 13, step: 1, value: dirt }, (value) => `${(dirt = value)} of ${MANY}`, () => anew()),
    ),
    make(
      "dl.figures",
      {},
      make("div", {}, make("dt", {}, "It holds acetylene"), full),
      make("div", {}, make("dt", {}, "It holds dirt"), dirty),
      make("div", {}, make("dt", {}, "It is empty"), empty),
      make("div", {}, make("dt", {}, "Alone, a molecule would leave after"), leaves),
    ),
  );
  anew();
  return box;
}

function scene({ pen, width, height, colour }: Paper, gas: Gas, paint: (name: string) => string): void {
  const scale = width / gas.wide;
  const face = height - 0.1 * width;
  const at = (x: number, y: number): [number, number] => [x * scale, face - y * scale];
  // The face, with its pocket.
  const [px] = gas.pocket;
  pen.fillStyle = paint("Slate");
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1.5;
  pen.beginPath();
  pen.moveTo(0, height);
  pen.lineTo(0, face);
  pen.lineTo(...at(px - 0.26, 0));
  pen.arc(...at(px, 0), 0.26 * scale, Math.PI, 0, true);
  pen.lineTo(...at(gas.wide, 0));
  pen.lineTo(width, height);
  pen.closePath();
  pen.fill();
  pen.stroke();
  gas.kinds.forEach((kind, n) => {
    const [x, y] = at(gas.places[2 * n]!, gas.places[2 * n + 1]!);
    const radius = 0.5 * KINDS[kind]!.size * scale;
    pen.fillStyle = colour(kind ? "coral" : "teal");
    // Whoever leaves on one side comes in on the other.
    for (const across of [x - width, x, x + width]) {
      if (across < -radius || across > width + radius) continue;
      pen.beginPath();
      pen.arc(across, y, radius, 0, 2 * Math.PI);
      pen.fill();
      pen.stroke();
    }
  });
}
