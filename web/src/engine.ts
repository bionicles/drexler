// The simulation, with its JSON answers given types. Everything drawn or calculated happens there.

import init, { App, ask_twin, facts as factsJson, programme as programmeJson, shaken as shakenInEngine } from "../pkg/apm_web.js";

/** Test benches that need a file of their own. */
type Bench = "joints" | "landing" | "leaving" | "round" | "twice" | "loading" | "zoo";

/** Written into the script by build.ts. */
declare const ASSETS: Record<"wasm" | "library" | "narration" | Bench, { url: string; size: number }>;

export const NARRATION = ASSETS.narration.url;

/** Facts about the current view (`Status` in apm-scene). */
export interface Status {
  /** Real width of the scene at the point of focus, m. */
  view_width: number;
  place: string;
  /** Cycles per second of one arm or mechanism, in real time. */
  hertz: number | null;
  parallel: number | null;
  /** Real seconds that pass per second of watching. */
  clock: number;
  /** Drawing style this moment asks for. */
  style: string | null;
  /** Paint name and meaning. */
  legend: [string, string][];
  /** Whether the chamber in view never gets anything to do, because the product is hollow there. */
  idle: boolean;
}

export type Word = [text: string, start: number, end: number];
export interface Line {
  id: string;
  start: number;
  end: number;
  words: Word[];
}
export interface Chapter {
  id: string;
  title: string;
  start: number;
  lines: Line[];
}
export interface Timeline {
  duration: number;
  voiced: boolean;
  chapters: Chapter[];
}

export type Evidence = "Demonstrated" | "Calculated" | "Simulated" | "Assumed" | "Open";
export interface Gap {
  title: string;
  chapter: string;
  evidence: Evidence;
  shown: string;
  missing: string;
  closes_with: string;
}

/** Something that has to be known first (`programme::Question` in apm-core). */
export interface Question {
  id: string;
  ask: string;
  unit: string;
  /** Lowest, middle and highest plausible answer, or the chance of a yes. */
  prior: { Decades: [number, number, number] } | { Plain: [number, number, number] } | { Yes: number };
  limit: { AtMost: number } | { AtLeast: number } | "Yes";
  stake: "Everything" | "Redesign" | "Slower";
  otherwise: string;
  basis: string;
}

/** Something one could pay for. */
export interface Experiment {
  id: string;
  name: string;
  how: string;
  chance: number;
  readings: { question: string }[];
  /** Lowest and highest price, dollars. */
  cost: [number, number];
}

/** How an experiment might turn out. */
export type News = "good" | "bad" | "nothing";

/** What to do with a sum of money (`programme::Plan`). */
export interface Programme {
  steps: { experiment: string; price: number; when: [number, number]; bad: number }[];
  spent: number;
  months: number;
  cleared: number;
  bad: number;
  fatal: number;
  /** Chance that the design can live with the answer, for each question. */
  chances: number[];
  dropped: string[];
}

export interface Material {
  id: string;
  name: string;
  role: string;
  /** Usual share that is solid. */
  fill: number;
}

/** Things that never change. */
export interface Facts {
  styles: { id: string; name: string }[];
  materials: Material[];
  gaps: Gap[];
  /** What one could change about the line: what to do, and what has to be shown first. */
  changes: { what: string; first: string; effort: Effort }[];
  /** What all mills of the factory weigh, kg. */
  mills: number;
  questions: Question[];
  experiments: Experiment[];
  timeline: Timeline;
  /** Colours of the paints in the picture, for legends. */
  paints: { name: string; light: string; dark: string }[];
  /** Which of them a film explains, and when. */
  keys: { span: [number, number]; meanings: [string, string][] }[];
  samples: Samples;
  aim: Aim;
  /** Turns/s, times in seconds, handle limit in nN and estimated hold in eV. */
  drum: { nominal: number; daily: number; dose: number; waits: number; pitch: number; force: number; binding: number };
  lock: {
    hits: number; dose: number; stick: number; wrong: number; blind: number; heads: number; poison: number;
    cold: number; warm: number; gas: number; changes: number; allowance: number; room: number; hot: number;
    capacity: number; pitch: number; row: number; speed: number;
  };
  /** Hydrogen release energy (eV), attempts/s, error allowance per step and number of crystals. */
  exhaust: { takes: number; tries: number; missed: number; visits: number };
  /** How long a tool touches the place where it has work to do, s, at a car a day. */
  stays: number;
  /** How hard a part pulls at the edge of the hand that moves it, Pa, if a car takes so long, s: as we propose, and in the film. */
  hands: [seconds: number, pull: number][];
  /** How warm the coolest and the hottest mills are, K. */
  warm: [cool: number, hot: number];
}

/** What it takes to put a tool in the right place. */
export interface Aim {
  /** With their stiffness along the softest and the stiffest direction, N/m. */
  tools: { name: string; basis: string; axes: [soft: number, stiff: number] }[];
  /** How far a tool may be off as we draw it, m, and how often it may be off by more. */
  reach: number;
  allowed: number;
  /** Pairs of carbon in a block, and reactions for each. */
  pairs: number;
  steps: number;
}

/** Joints to tear (`strategy::latch::Samples`). */
export interface Samples {
  pad_modulus: number;
  joints: { name: string; faces: { energy: number; strength: number } }[];
  /** Stiffness of the blocks, Pa. */
  modulus: number;
  /** What the blocks themselves bear, Pa. */
  block: number;
  /** What a joint has to bear, Pa. */
  needed: number;
}

export interface Product {
  id: string;
  name: string;
  /** Longest side, m. */
  length: number;
  stages: number;
}

/** How a factory puts parts together (`DESIGNS` in apm-scene): the book's arms, our line, or one above the other. */
export const DESIGN = { arms: 0, line: 1, both: 2 } as const;
export type Design = (typeof DESIGN)[keyof typeof DESIGN];

/** Energy per kilogram, J. */
export interface Energy {
  bonding: number;
  purification: number;
  motion: number;
}

/** One material of a product, at the fill used. */
export interface MaterialLine {
  material: string;
  name: string;
  mass: number;
  blocks: number;
  fill: number;
  /** kg/m³. */
  density: number;
  /** Stiffness, Pa. */
  modulus: number;
  strength: number;
}

/** What it takes to make a product (`BuildPlan` in apm-core). */
export interface Plan {
  stages: { chamber: [number, number, number]; period: number; arm_hz: number; chambers: number }[];
  materials: MaterialLine[];
  feedstock: { element: string; mass: number; source: string }[];
  mass: number;
  atoms: number;
  blocks: number;
  latency: number;
  one_tip_years: number;
  energy: Energy;
  energy_total: number;
  mill_power: number;
  recycling: { blocks: number; molecules: number; energy: number; virgin_energy: number };
}

/** A file on its way. */
type Contents = ReadableStream<Uint8Array<ArrayBuffer>>;

/** Shadow map side, texels. */
const SHADOWS = 2048;

/** The biggest file. Asked for at once, so that it arrives alongside everything else. Its contents can be read only once. */
let library = "gpu" in navigator ? fetched(ASSETS.library.url) : undefined;
// Whoever needs it will hear about a failure; until then it is not an accident.
library?.catch(() => undefined);

/** How heat shakes a tool: how far along its softest and its stiffest direction (m), the angle from a row of atoms to the
 *  stiffest one, and the chance that it is off by more than `reach` metres. */
export function shaken(tool: number, reach: number, kelvin: number): { trembles: [soft: number, stiff: number]; turn: number; miss: number } {
  const [soft, stiff, turn, miss] = shakenInEngine(tool, reach, kelvin) as unknown as [number, number, number, number];
  return { trembles: [soft, stiff], turn, miss };
}

/** Fetches what a test bench shows. */
export async function load<T>(name: Bench): Promise<T> {
  return (await new Response(unpacked(await fetched(ASSETS[name].url))).json()) as T;
}

/** Starts the calculating half, which works in every browser. */
export async function loadFacts(): Promise<Facts> {
  const wasm = unpacked(await fetched(ASSETS.wasm.url));
  await init({ module_or_path: new Response(wasm, { headers: { "Content-Type": "application/wasm" } }) });
  // Apostrophes in the engine's texts are typewriter ones; print them properly.
  return JSON.parse(factsJson().replaceAll("'", "’")) as Facts;
}

/** Plans what to find out next with so many dollars, supposing that some experiments have turned out like this. */
export type Effort = "Drawing" | "Test" | "Research";
export type Station = "Strips" | "Mills" | "Cooling" | "Arms";
export type Fault = "Tracks" | "Mills" | "Tools" | "Water" | "Arms" | "Seals";

/** What gauges along the line show (`twin::Reading` in apm-core). */
export interface Reading {
  cars: number;
  blocks: number;
  scrap: number;
  tools: number;
  water: [leaves: number, hottest: number];
  traffic: number;
  arms: number;
  stray: number;
}

/** What someone in the control room wants to know (`twin::Asked`). */
export interface Asked {
  /** Positions in `Facts.changes`. */
  changes: number[];
  wanted: number;
  broken: [Fault, number] | null;
  seed: number;
  old_cars: boolean;
  /** Spare mills for every nine, and days until all of them are replaced. */
  care: { spares: number; renewed: number };
  /** Hours until what broke at eight in the morning is repaired. */
  repair: number;
}

/** A day on which something breaks (`twin::day::Day`), read every quarter of an hour. */
export interface Day {
  /** Blocks on the shelves, in cars. */
  shelves: number[];
  /** Cars that left since midnight. */
  cars: number[];
  /** Hours after midnight at which the twin named the fault, and at which a car first had to wait. */
  found: number | null;
  waited: number | null;
  /** Cars that are missing in the evening. */
  missing: number;
}

/** Mills behind each other (`twin::stack::Stack`). */
export interface Stack {
  sheets: number;
  depth: number;
  left: number;
  heat: number;
  water: [flow: number, leaves: number];
  scrap: number;
}

/** `twin::Answer`. */
export interface Answer {
  limits: [Station, number][];
  slowest: Station;
  should: Reading;
  seen: Reading;
  diagnosis: { fault: [Fault, number] | null; clearer: number; misfit: number };
  year: [average: number, badDay: number, shelves: number];
  /** Share of the shelves without supply before the mills are renewed, and days until it is one in a hundred. */
  silent: [worst: number, days: number];
  /** One car out of one car's worth of blocks: share of the shelves that run empty, and seconds until the first does. */
  order: { empty: number; first: number | null };
  way: [change: number, cars: number][];
  day: Day | null;
  /** Mills for a car every thirty seconds: for the car as it is, and for a light one. */
  full: [asItIs: Stack | null, light: Stack | null];
}

/** Asks the twin of the line. */
export function askTwin(asked: Asked): Answer {
  return JSON.parse(ask_twin(JSON.stringify(asked))) as Answer;
}

export function programme(budget: number, news: [string, News][]): Programme {
  return JSON.parse(programmeJson(budget, JSON.stringify(news))) as Programme;
}

/** The drawing half, which needs WebGPU. */
export class Engine {
  readonly products: Product[];

  private constructor(readonly app: App) {
    this.products = JSON.parse(app.products()) as Product[];
  }

  /** Fetches the geometry and starts drawing. `progress` hears how much has arrived, 0 to 1. */
  static async start(canvas: HTMLCanvasElement, progress: (share: number) => void): Promise<Engine> {
    // A second start asks again. The browser will have kept it.
    const asked = library ?? fetched(ASSETS.library.url);
    library = undefined;
    let received = 0;
    const counted = (await asked).pipeThrough(
      new TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>({
        transform(chunk, controller) {
          received += chunk.length;
          progress(received / ASSETS.library.size);
          controller.enqueue(chunk);
        },
      }),
    );
    const bytes = await new Response(unpacked(counted)).arrayBuffer();
    return new Engine(await App.create(canvas, new Uint8Array(bytes), SHADOWS));
  }

  /** True once the system has taken the graphics device away, as phones do in the background. */
  get lost(): boolean {
    return this.app.is_lost();
  }

  /** Draws the moment `t` of the tour. Atoms jiggle by the clock `now`, s. */
  story(t: number, now: number): Status {
    return JSON.parse(this.app.draw_story(t, now)) as Status;
  }

  /** Draws free play after `seconds` more of watching; negative seconds take things apart. */
  workshop(product: number, design: Design, seconds: number, zoom: number, style: number, now: number): Status {
    return JSON.parse(this.app.draw_workshop(product, design, seconds, zoom, style, now)) as Status;
  }

  /** Plans a build, with arms or on a line. `fills` holds one number per material. NaN means the usual, here as for speed and block size. */
  plan(product: number, fills: Float64Array, line: boolean): Plan {
    return JSON.parse(this.app.plan(product, line, NaN, NaN, fills)) as Plan;
  }
}

/** The contents of a file. Hosts answer with a page of their own when they do not have it, so the status counts. */
async function fetched(url: string): Promise<Contents> {
  const response = await fetch(url);
  if (!response.ok || !response.body) throw new Error(`could not fetch ${url} (${response.status})`);
  return response.body;
}

function unpacked(contents: Contents): Contents {
  return contents.pipeThrough(new DecompressionStream("gzip"));
}
