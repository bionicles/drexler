// Starts everything and draws every frame.

import { Awake } from "./awake";
import { Captions } from "./captions";
import { StoryClock } from "./clock";
import { find, isControl, press, write } from "./dom";
import { clamp } from "./ease";
import { Engine, loadFacts, NARRATION, type Facts, type Status } from "./engine";
import { Gestures } from "./gestures";
import { PriceList } from "./pricelist";
import { Readouts } from "./readouts";
import { Scrubber } from "./scrubber";
import { RoadmapSheet } from "./sheets/roadmap";
import { Sheet } from "./sheets/sheet";
import { fillTruth } from "./sheets/truth";
import { Sound } from "./sound";
import { Stage } from "./stage";
import { showStill } from "./still";
import { Theme } from "./theme";
import { Workshop } from "./workshop";

/** What the page is showing. The styles follow `data-mode` on the body. */
type Mode = "intro" | "tour" | "ending" | "workshop";

const canvas = find<HTMLCanvasElement>("#canvas");

class Page {
  private mode: Mode = "intro";
  private engine: Engine | undefined;
  private workshop: Workshop | undefined;
  private last = 0;
  private chapter = 0;
  private styleShown = 0;
  private readonly clock: StoryClock;
  private readonly scrubber: Scrubber;
  private readonly captions: Captions;
  private readonly prices: PriceList;
  private readonly readouts: Readouts;
  private readonly stage: Stage;
  private readonly gestures = new Gestures(canvas);
  private readonly theme = new Theme();
  private readonly sound = new Sound();
  private readonly awake = new Awake();
  private readonly planSheet = new Sheet("plan");
  private readonly voice = find<HTMLAudioElement>("#voice");

  constructor(private readonly facts: Facts) {
    const { chapters, duration } = facts.timeline;
    this.voice.src = NARRATION;
    this.clock = new StoryClock(this.voice, duration, () => this.playingChanged());
    this.scrubber = new Scrubber(chapters, this.clock, () => this.moved());
    this.captions = new Captions(
      find("#caption"),
      chapters.flatMap((chapter) => chapter.lines),
    );
    this.prices = new PriceList(facts);
    this.readouts = new Readouts(facts.paints);
    const panels = [...document.querySelectorAll<HTMLElement>(".foot, .sheet")];
    this.stage = new Stage(canvas, find("#label"), panels, () => this.scrubber.refresh());
    this.listen();
    this.playingChanged();
    requestAnimationFrame((now) => this.frame(now));
  }

  /** Takes on the drawing half: at the start, and again if the system took the old one away. */
  use(engine: Engine): void {
    this.engine = engine;
    this.styleShown = 0;
    if (this.workshop) this.workshop.engine = engine;
    else this.workshop = new Workshop(engine, this.facts, this.planSheet, () => this.gestures.home());
  }

  private listen(): void {
    const truth = new Sheet("truth");
    fillTruth(truth, this.facts.gaps);
    find("#open-truth").addEventListener("click", () => truth.toggle());
    const roadmap = new Sheet("roadmap");
    new RoadmapSheet(roadmap, this.facts);
    for (const link of document.querySelectorAll("[data-roadmap]")) link.addEventListener("click", () => roadmap.show());
    find("#start").addEventListener("click", () => {
      this.go("tour");
      this.clock.play();
      find("#play").focus({ preventScroll: true });
    });
    find("#play").addEventListener("click", () => this.clock.toggle());
    for (const link of document.querySelectorAll<HTMLElement>("[data-go]")) {
      link.addEventListener("click", () => this.go(link.dataset.go as Mode));
    }
    find("#captions").addEventListener("click", (event) => {
      press(event.currentTarget as Element, !document.body.toggleAttribute("data-quiet"));
    });
    find("#sound").addEventListener("click", (event) => {
      const muted = !this.voice.muted;
      this.voice.muted = this.sound.muted = muted;
      press(event.currentTarget as Element, !muted);
      find("#sound use").setAttribute("href", muted ? "#i-silence" : "#i-sound");
    });
    // Browsers allow sound only after a tap.
    window.addEventListener("click", () => this.sound.unlock());
    window.addEventListener("keydown", (event) => this.key(event));
    document.addEventListener("visibilitychange", () => {
      if (!document.hidden) return;
      // The tour waits for the viewer to come back.
      this.clock.pause();
      this.sound.update(null, false);
    });
  }

  private go(mode: Mode): void {
    if (mode === "tour" && this.clock.over) mode = "ending";
    if (mode === this.mode) return;
    this.mode = mode;
    document.body.dataset.mode = mode;
    Sheet.closeAll();
    this.gestures.home();
    this.stage.quality.cut();
    if (mode === "workshop") this.clock.pause();
  }

  /** The viewer went to another moment of the tour. */
  private moved(): void {
    this.playingChanged();
    this.stage.quality.cut();
  }

  private playingChanged(): void {
    const { playing, over } = this.clock;
    if (playing) this.gestures.home();
    void this.awake.keep(playing);
    if (playing || this.mode === "tour" || this.mode === "ending") this.go("tour");
    const [icon, label] = playing ? ["pause", "Pause"] : over ? ["again", "Watch again"] : ["play", "Play"];
    find("#play use").setAttribute("href", `#i-${icon}`);
    find("#play").setAttribute("aria-label", label!);
  }

  private key(event: KeyboardEvent): void {
    if (event.key !== " " || event.defaultPrevented || isControl(event.target)) return;
    event.preventDefault();
    if (this.mode === "workshop") this.workshop?.toggle();
    else if (this.mode !== "intro") this.clock.toggle();
  }

  /** One frame. Browsers do not call this while the page is hidden. */
  private frame(now: number): void {
    requestAnimationFrame((next) => this.frame(next));
    const elapsed = now - this.last;
    this.last = now;
    const t = this.clock.tick(now);
    const status = this.draw(t, elapsed);
    this.captions.update(t);
    this.prices.update(t, this.mode === "tour");
    if (this.mode === "tour" || this.mode === "ending") this.scrubber.update(t);
    const chapter = this.scrubber.chapterAt(t);
    if (chapter !== this.chapter) this.stage.quality.cut();
    this.chapter = chapter;
    const running = this.mode === "workshop" ? !!this.workshop?.running : this.clock.playing;
    this.sound.update(status?.hertz ?? null, running);
  }

  private draw(t: number, elapsed: number): Status | undefined {
    const { engine, workshop } = this;
    if (!engine || !workshop) return undefined;
    if (engine.lost) {
      engine.app.free();
      this.engine = undefined;
      void startEngine(this);
      return undefined;
    }
    const dt = clamp(elapsed / 1000, 0, 0.1);
    this.stage.quality.sample(elapsed);
    this.stage.tick(engine, dt);
    engine.app.set_darkness(this.theme.tick(dt));
    const { yaw, pitch, distance } = this.gestures.tick(dt);
    engine.app.set_orbit(yaw, pitch, distance);
    const status = this.mode === "workshop" ? workshop.draw(dt) : engine.story(t);
    this.readouts.update(status, this.stage.width);
    this.dress(engine, workshop.style ?? this.facts.styles.findIndex(({ id }) => id === status.style));
    return status;
  }

  /** Changes the drawing style. No choice (-1) means the first. */
  private dress(engine: Engine, choice: number): void {
    const style = Math.max(0, choice);
    if (style === this.styleShown) return;
    this.styleShown = style;
    engine.app.set_style(style);
  }
}

/** Starts the picture. Without it, the page still has its voice, captions and notes. */
async function startEngine(page: Page): Promise<void> {
  const progress = (share: number) => write(find("#ready"), `Getting ready, ${Math.round(share * 100)} %`);
  try {
    if (!("gpu" in navigator)) throw new Error(isSecureContext ? "no WebGPU" : "not secure");
    page.use(await Engine.start(canvas, progress));
    document.body.dataset.picture = "live";
  } catch (reason) {
    console.warn("There is no moving picture:", reason);
    showStill(find("#picture"), [...document.querySelectorAll<HTMLElement>(".foot")]);
    notice(`${explain(reason)} You can still listen and read along.`);
  }
}

function explain(reason: unknown): string {
  switch (reason instanceof Error && reason.message) {
    case "not secure":
      return "The moving picture needs a secure address, one that starts with https.";
    case "no WebGPU":
      return "The moving picture needs WebGPU, which this browser does not have. Safari 26 or newer has it on iPhone, iPad and Mac, and so do recent versions of Chrome, Edge and Firefox.";
    default:
      return "The moving picture could not start on this device.";
  }
}

function notice(text: string): void {
  const element = find("#notice");
  element.hidden = false;
  write(element, text);
}

async function begin(): Promise<void> {
  const page = new Page(await loadFacts());
  await startEngine(page);
  write(find("#ready"), "Eight minutes, with sound");
  find<HTMLButtonElement>("#start").disabled = false;
}

begin().catch((reason: unknown) => {
  console.error(reason);
  notice("The page did not load completely. Please check your connection and reload.");
});
