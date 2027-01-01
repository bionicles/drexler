// How joints tear, at every size. The films come from crates/apm-core/scripts/tear_joints.py.

import { make, write } from "../dom";
import type { Samples } from "../engine";
import { length, percent, rounded } from "../format";
import { bench, choice, moving, plot, type Paper } from "./bench";
import { bears, crackLength, type Faces, type Tearing, type Way } from "./tearing";

/** Lengths of joints one can choose, as powers of ten of metres. */
const LENGTHS = { least: -7.5, most: 0, usual: -2 };
/** One film takes this long, and then waits, s. */
const TAKES = 5;
const WAITS = 1.2;

/** A pull in words: "4 megapascals". */
const pressure = (pascals: number) => (pascals >= 1e9 ? `${rounded(pascals / 1e9)} gigapascals` : `${rounded(pascals / 1e6)} megapascals`);

export function joints({ joints, modulus, block, needed }: Samples, tearing: Tearing): HTMLElement {
  let joint = joints[0]!;
  let load: Way = "pull";
  let metres = 10 ** LENGTHS.usual;
  let since = 0;
  let now = 0;

  const film = () => {
    const { ratios, loads } = tearing;
    const ratio = metres / crackLength(joint.faces, modulus);
    // The nearest of those there are.
    const far = (index: number) => Math.abs(Math.log(ratios[2 * index]! / ratio));
    const nearest = loads[load].films.reduce((best, _, index) => (far(index) < far(best) ? index : best), 0);
    // Openings of long cracks grow with the root of the length.
    const wider = Math.sqrt(Math.max(1, ratio / ratios[2 * nearest]!));
    return { ...loads[load].films[nearest]!, wider: ratio > ratios.at(-1)! ? wider : 1 };
  };
  /** How much larger than they are openings are drawn, if they may reach `share` of the block's length. */
  const magnified = (share: number) => {
    const { energy, strength } = joint.faces;
    const { open, wider } = film();
    const widest = wider * Math.max(...open.at(-1)!);
    return (share * metres) / ((widest * energy) / (Math.E * strength));
  };

  const picture = moving("Two blocks that are pulled apart, and the joint between them", 0.8, (paper, seconds) => {
    now = seconds;
    const { force, open, back } = film();
    const turn = (seconds - since) % (TAKES + WAITS);
    // Those who want no movement see it half open.
    const at = seconds ? Math.min(1, turn / TAKES) * (force.length - 1) : 0.4 * (force.length - 1);
    const before = Math.min(Math.floor(at), force.length - 2);
    const mix = (values: number[][]) => values[before]!.map((value, i) => value + (at - before) * (values[before + 1]![i]! - value));
    const pull = force[before]! + (at - before) * (force[before + 1]! - force[before]!);
    blocks(paper, mix(open), mix(back), Math.max(...open.at(-1)!), tearing.tall, load, pull / Math.max(...force));
  });
  const chart = moving("What a joint bears against its size", 0.62, (paper) =>
    curves(paper, { joints, modulus, block, needed, joint, metres }, (faces, long) => Math.min(block, bears(tearing, "pull", faces, modulus, long))),
  );

  const [size, drawn] = [make("output", {}), make("small", {})];
  const [asks, holds, compares, verdict] = [make("dt", {}), make("dd", {}), make("dt", {}), make("dd", {})];
  const slider = make("input", {
    type: "range",
    min: String(LENGTHS.least),
    max: String(LENGTHS.most),
    step: "0.05",
    value: String(LENGTHS.usual),
    "aria-label": "Length of the joint",
  }) as HTMLInputElement;
  const renew = () => {
    since = now;
    metres = 10 ** Number(slider.value);
    const straight = bears(tearing, "pull", joint.faces, modulus, metres);
    const most = bears(tearing, load, joint.faces, modulus, metres);
    write(size, length(metres));
    slider.setAttribute("aria-valuetext", length(metres));
    // Weaker than the joint, the blocks go first.
    write(holds, pressure(Math.min(most, block)));
    if (load === "lift") {
      write(asks, "Opening stress");
      write(compares, "Share of straight pull strength");
      write(verdict, most > block ? "The blocks break first" : percent(most / straight));
    } else {
      write(asks, "Breaking stress");
      write(compares, `Required for a sudden stop · ${pressure(needed)}`);
      write(verdict, most > block ? "Enough: the blocks would break first" : most >= needed ? "Enough" : "Not enough");
    }
    const larger = magnified(0.2);
    // Sums for small bends say little about large ones.
    write(
      drawn,
      larger < 3
        ? "The bend is too large for this model. The block itself may break."
        : `The gap is drawn ${rounded(larger, 1)} times larger than it is.`,
    );
  };
  slider.addEventListener("input", renew);
  renew();
  return bench(
    "Computed",
    "We spread the strength of a simulated bolt evenly along the joint. We still need to model how a crack breaks individual bolts.",
    choice("Joint", ["Bare", "In the film", "Ideal"], (index) => {
      joint = joints[index]!;
      renew();
    }),
    choice("Direction of pull", ["Pull it straight", "Lift one edge"], (index) => {
      load = index ? "lift" : "pull";
      renew();
    }),
    picture,
    drawn,
    make("div.mixer.named", {}, make("label", {}, make("span", {}, "Joint length"), slider, size)),
    make("dl.figures", { "aria-live": "polite" }, make("div", {}, asks, holds), make("div", {}, compares, verdict)),
    make("p", {}, "A longer crack opens under less stress. For a straight pull we leave a tenth of the joint unbonded. Marks along the gap show where the surfaces still pull on each other."),
    plot(chart, "Breaking stress (Pa)", "Joint length", "Straight pull, both axes logarithmic. The dot marks your length and bolt coverage. The horizontal line marks the stress in a sudden stop."),
  );
}

/** Two blocks, one the mirror image of the other. */
function blocks(paper: Paper, open: number[], back: number[], widest: number, tall: number, load: Way, force: number): void {
  const { pen, width, height, colour } = paper;
  const long = 0.7 * width;
  const [left, middle] = [0.5 * (width - long), 0.5 * height];
  const scale = (0.2 * long) / widest;
  const last = open.length - 1;
  const x = (i: number) => left + (long * i) / last;
  // Half of the gap belongs to each block, and what is between face and back moves with both.
  const y = (i: number, up: number) => 0.5 * scale * (open[i]! + up * (back[i]! - open[i]!)) + up * tall * long;
  const line = (side: number, up: number) => open.forEach((_, i) => pen.lineTo(x(i), middle - side * y(i, up)));
  pen.lineJoin = "round";
  for (const side of [1, -1]) {
    pen.beginPath();
    line(side, 0);
    for (let i = last; i >= 0; i--) pen.lineTo(x(i), middle - side * y(i, 1));
    pen.closePath();
    pen.fillStyle = colour("teal");
    pen.fill();
    pen.strokeStyle = colour("paper");
    pen.lineWidth = 1;
    pen.globalAlpha = 0.45;
    for (const up of [0.25, 0.5, 0.75]) {
      pen.beginPath();
      line(side, up);
      pen.stroke();
    }
    for (let i = 4; i < last; i += 4) {
      pen.beginPath();
      pen.moveTo(x(i), middle - side * y(i, 0));
      pen.lineTo(x(i), middle - side * y(i, 1));
      pen.stroke();
    }
    pen.globalAlpha = 1;
  }
  // What still holds: the harder it pulls, the darker.
  pen.strokeStyle = colour("ink");
  pen.lineWidth = 3;
  open.forEach((gap, i) => {
    const along = i / last;
    const free = load === "lift" ? along < 0.05 : Math.abs(along - 0.5) < 0.05;
    pen.globalAlpha = free ? 0 : Math.sqrt(Math.min(1, Math.max(0, gap * Math.exp(1 - gap))));
    pen.beginPath();
    pen.moveTo(x(i), middle - y(i, 0) - 1.5);
    pen.lineTo(x(i), middle + y(i, 0) + 1.5);
    pen.stroke();
  });
  pen.globalAlpha = 1;
  // Arrows as long as the force is large.
  const reach = 6 + 26 * force;
  const arrow = (at: number, from: number, side: number) => {
    const tip = from - side * reach;
    pen.beginPath();
    pen.moveTo(at, from);
    pen.lineTo(at, tip);
    pen.moveTo(at - 4, tip + side * 5);
    pen.lineTo(at, tip);
    pen.lineTo(at + 4, tip + side * 5);
    pen.stroke();
  };
  pen.strokeStyle = colour("ink");
  pen.lineWidth = 1.75;
  pen.lineCap = "round";
  for (const side of [1, -1]) {
    if (load === "lift") arrow(left - 9, middle - side * y(0, 0.5), side);
    else for (const i of [4, 12, 20, 28]) arrow(x(i), middle - side * (y(i, 1) + 4), side);
  }
}

/** What joints of every size bear when they are pulled straight, and what they have to. The chosen one stands out. */
function curves(
  { pen, width, height, colour }: Paper,
  { joints, needed, joint, metres }: Samples & { joint: Samples["joints"][number]; metres: number },
  bears: (faces: Faces, metres: number) => number,
): void {
  const [left, right, top, bottom] = [56, width - 52, 10, height - 34];
  const [low, high] = [4, 8.5];
  const across = (log: number) => left + ((log - LENGTHS.least) / (LENGTHS.most - LENGTHS.least)) * (right - left);
  const up = (pascals: number) => bottom - ((Math.log10(pascals) - low) / (high - low)) * (bottom - top);
  const { fontFamily } = getComputedStyle(pen.canvas);
  pen.font = `12px ${fontFamily}`;
  pen.lineWidth = 1;
  pen.textBaseline = "middle";
  for (const [log, name] of [[4, "10 kPa"], [6, "1 MPa"], [8, "100 MPa"]] as const) {
    pen.strokeStyle = colour("line");
    pen.beginPath();
    pen.moveTo(left, up(10 ** log));
    pen.lineTo(right, up(10 ** log));
    pen.stroke();
    pen.fillStyle = colour("quiet");
    pen.textAlign = "right";
    pen.fillText(name, left - 5, up(10 ** log), left - 6);
  }
  pen.textAlign = "center";
  for (const [log, name] of [[-7, "100 nm"], [-5, "10 µm"], [-3, "1 mm"], [-1, "10 cm"]] as const) pen.fillText(name, across(log), bottom + 12);
  pen.fillText("Length of the joint", 0.5 * (left + right), bottom + 27);
  // What a hard stop takes.
  pen.strokeStyle = colour("ink");
  pen.setLineDash([5, 4]);
  pen.beginPath();
  pen.moveTo(left, up(needed));
  pen.lineTo(right, up(needed));
  pen.stroke();
  pen.setLineDash([]);
  const label = (text: string, x: number, y: number, name: "ink" | "quiet", side: CanvasTextAlign) => {
    pen.textAlign = side;
    pen.lineWidth = 4;
    pen.strokeStyle = colour("paper");
    pen.strokeText(text, x, y);
    pen.fillStyle = colour(name);
    pen.fillText(text, x, y);
  };
  // The chosen one is drawn last, over the others.
  for (const one of [...joints].sort((a, b) => Number(a === joint) - Number(b === joint))) {
    pen.strokeStyle = colour(one === joint ? "coral" : "quiet");
    pen.setLineDash([[2, 3], [8, 3], []][joints.indexOf(one)]!);
    pen.lineWidth = 2;
    pen.beginPath();
    for (let log = LENGTHS.least; log <= LENGTHS.most + 1e-6; log += 0.125) pen.lineTo(across(log), up(bears(one.faces, 10 ** log)));
    pen.stroke();
    pen.setLineDash([]);
  }
  label("A hard stop", left + 4, up(needed) + 10, "ink", "left");
  label("Blocks break", left + 4, up(bears(joint.faces, 10 ** LENGTHS.least)) + 11, "quiet", "left");
  joints.forEach((one, i) => label(["Bare", "In the film", "Ideal"][i]!, right + 6, up(bears(one.faces, 10 ** LENGTHS.most)), one === joint ? "ink" : "quiet", "left"));
  const [x, y] = [across(Math.log10(metres)), up(bears(joint.faces, metres))];
  pen.beginPath();
  pen.arc(x, y, 6, 0, 2 * Math.PI);
  pen.fillStyle = colour("coral");
  pen.fill();
  pen.lineWidth = 2;
  pen.strokeStyle = colour("paper");
  pen.stroke();
}
