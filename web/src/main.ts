// Starts everything and draws every frame.

import { Awake } from "./awake";
import { Captions } from "./captions";
import { StoryClock } from "./clock";
import { find, isControl, press, write } from "./dom";
import { clamp } from "./ease";
import { loadFacts, NARRATION, type Engine, type Facts } from "./engine";
import { minutes } from "./format";
import { Gestures, type Slide } from "./gestures";
import { notify } from "./notice";
import { Picture } from "./picture";
import { PriceList } from "./pricelist";
import { Readouts } from "./readouts";
import { Scrubber } from "./scrubber";
import { Contents } from "./sheets/contents";
import { RoadmapSheet } from "./sheets/roadmap";
import { TwinSheet } from "./sheets/twin";
import { Sheet } from "./sheets/sheet";
import { fillTranscript } from "./sheets/transcript";
import { fillTruth } from "./sheets/truth";
import { Zoo } from "./sheets/zoo";
import { Sound } from "./sound";
import { speedMenu } from "./speed";
import { Stage } from "./stage";
import { Theme } from "./theme";
import { Workshop } from "./workshop";

/** What the page is showing. The styles follow `data-mode` on the body. */
type Mode = "intro" | "tour" | "ending" | "workshop";

/** Everything a viewer does arrives as one of these. */
const STIRRING = ["pointerdown", "pointermove", "pointerup", "wheel", "keydown", "input", "change", "click", "focusin"];
/** So long after that, something on the page may still be moving, ms. */
const SETTLING = 700;
/** How long the first frame after a rest is taken to last, ms. */
const FRAME = 1000 / 60;
/** One part in so many of what the picture depends on is too little to see, even where it adds up as a movement settles. */
const VISIBLE = 1e6;

class Page {
  private mode: Mode = "intro";
  private workshop: Workshop | undefined;
  private chapter = 0;
  /** When something last happened, and when the last frame was, unless the page is at rest. */
  private stirred = 0;
  private last: number | undefined;
  /** All that the picture on the canvas depends on. */
  private shown = "";
  private hertz: number | null = null;
  /** Atoms jiggle by this clock, s. It stands still when the machines do, so that one can look at a moment in peace. */
  private watched = 0;
  private readonly clock: StoryClock;
  private readonly scrubber: Scrubber;
  private readonly captions: Captions;
  private readonly prices: PriceList;
  private readonly readouts: Readouts;
  private readonly stage: Stage;
  private readonly picture: Picture;
  private readonly gestures: Gestures;
  private readonly theme = new Theme(() => this.stir());
  private readonly sound = new Sound();
  private readonly awake = new Awake();
  private readonly planSheet = new Sheet("plan");
  private readonly voice = find<HTMLAudioElement>("#voice");
  private readonly ready = find("#ready");
  private readonly recentre = find("#recentre");
  private contents!: Contents;

  constructor(private readonly facts: Facts) {
    const { chapters, duration } = facts.timeline;
    const canvas = find<HTMLCanvasElement>("#canvas");
    this.voice.src = NARRATION;
    this.gestures = new Gestures(canvas, {
      followed: (dx, dy) => [...(this.picture.live()?.app.followed(dx, dy) ?? [0, 0, 0])] as Slide,
      leap: (x, y) => {
        const { left, top, width, height } = canvas.getBoundingClientRect();
        return this.mode === "workshop" && !!this.workshop?.leap((x - left) / width, (y - top) / height);
      },
    });
    this.clock = new StoryClock(this.voice, duration, () => this.playingChanged());
    this.scrubber = new Scrubber(chapters, this.clock, () => this.moved());
    this.captions = new Captions(
      find("#caption"),
      chapters.flatMap((chapter) => chapter.lines),
    );
    this.prices = new PriceList(facts);
    this.readouts = new Readouts(facts.paints);
    this.stage = new Stage(canvas, find("#label"), [...document.querySelectorAll<HTMLElement>(".foot, .sheet")], () => {
      this.scrubber.refresh();
      this.stir();
    });
    this.picture = new Picture(
      canvas,
      (share) => write(this.ready, `Getting ready, ${Math.round(share * 100)}%`),
      (engine) => this.use(engine),
    );
    this.listen();
    this.playingChanged();
    const start = find<HTMLButtonElement>("#start");
    const tell = () => {
      write(this.ready, `${minutes(duration / this.clock.speed)}, with sound`);
      write(find("#tour-speed"), ` at ${this.clock.speed}×`);
    };
    speedMenu(find<HTMLSelectElement>("#speed"), (speed) => {
      this.clock.speed = speed;
      this.scrubber.refresh();
      this.scrubber.update(this.clock.time);
      for (const stamp of document.querySelectorAll<HTMLElement>("[data-start]")) {
        write(stamp, minutes(Number(stamp.dataset.start) / speed));
      }
      if (!start.disabled) tell();
    });
    void this.picture.start().then(() => {
      tell();
      start.disabled = false;
    });
  }

  /** Takes on an engine, or does without. */
  private use(engine: Engine | undefined): void {
    if (engine) this.workshop ??= new Workshop(this.facts, engine.products, this.planSheet, (from) => this.gestures.home(from));
    this.workshop?.use(engine);
    // There is nothing to build with now.
    if (this.picture.isStill && this.mode === "workshop") this.go("tour");
    this.shown = "";
    this.hertz = null;
    this.stir();
  }

  private listen(): void {
    const truth = new Sheet("truth");
    fillTruth(truth, this.facts);
    find("#open-truth").addEventListener("click", () => truth.toggle());
    const roadmap = new Sheet("roadmap");
    new RoadmapSheet(roadmap, this.facts);
    const twin = new Sheet("twin");
    const room = new TwinSheet(twin, this.facts);
    for (const button of document.querySelectorAll("[data-twin]")) {
      button.addEventListener("click", () => {
        room.open();
        twin.show();
      });
    }
    const watch = (t: number) => {
      this.go("tour");
      this.clock.seek(t);
      this.moved();
      Sheet.closeAll();
    };
    const transcript = new Sheet("transcript");
    fillTranscript(transcript, this.facts.timeline, watch);
    const contents = new Sheet("contents");
    this.contents = new Contents(contents, this.facts.timeline, watch);
    const map = find("#map");
    map.hidden = true;
    this.recentre.addEventListener("click", () => {
      this.gestures.home();
      // It is about to go away.
      find("#canvas").focus({ preventScroll: true });
    });
    find("#open-map").addEventListener("click", () => {
      if (this.mode === "workshop") map.hidden = !map.hidden;
      else contents.toggle();
    });
    for (const [link, sheet] of [["[data-roadmap]", roadmap], ["[data-transcript]", transcript], ["[data-zoo]", new Zoo(this.facts)]] as const) {
      for (const button of document.querySelectorAll(link)) button.addEventListener("click", () => sheet.show());
    }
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
    for (const kind of STIRRING) window.addEventListener(kind, () => this.stir(), { capture: true, passive: true });
    document.addEventListener("visibilitychange", () => {
      this.stir();
      if (!document.hidden) return;
      // The tour waits for the viewer to come back.
      this.clock.pause();
      this.sound.update(null, false);
    });
  }

  private go(mode: Mode): void {
    if (mode === "tour" && this.clock.over) mode = "ending";
    if (mode === this.mode) return;
    find<HTMLButtonElement>("#open-map").disabled = mode === "workshop" && find<HTMLInputElement>("#zoom").disabled;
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
    this.stir();
  }

  private key(event: KeyboardEvent): void {
    if (event.key !== " " || event.defaultPrevented || isControl(event.target)) return;
    event.preventDefault();
    if (this.mode === "workshop") this.workshop?.toggle();
    else if (this.mode !== "intro") this.clock.toggle();
  }

  private get running(): boolean {
    return this.mode === "workshop" ? !!this.workshop?.running : this.clock.playing;
  }

  /** Something may have changed, so look again, for a while. */
  private stir(): void {
    this.stirred = performance.now();
    if (this.last !== undefined) return;
    this.last = this.stirred - FRAME;
    this.ask();
  }

  private ask(): number {
    return requestAnimationFrame((now) => this.frame(now));
  }

  /** One frame. Browsers do not call this while the page is hidden, and we ask for none while nothing moves. */
  private frame(now: number): void {
    // Asked for first, so that the page goes on even if something goes wrong in this one.
    const next = this.ask();
    const elapsed = Math.max(0, now - this.last!);
    this.last = now;
    const moving = now - this.stirred < SETTLING;
    if (this.running || moving) this.stage.quality.stir();
    const t = this.clock.tick(elapsed / 1000);
    const drawn = this.draw(t, clamp(elapsed / 1000, 0.001, 0.1), moving);
    if (drawn) this.stage.quality.sample(elapsed);
    else this.stage.quality.rest();
    this.captions.update(t);
    this.prices.update(t, this.mode === "tour");
    if (this.mode === "tour" || this.mode === "ending") this.scrubber.update(t);
    const chapter = this.scrubber.chapterAt(t);
    if (chapter !== this.chapter) this.stage.quality.cut();
    this.contents.update(chapter);
    this.recentre.hidden = !this.gestures.isAway;
    this.chapter = chapter;
    this.sound.update(this.hertz, this.running);
    if (this.running || moving || drawn || this.stage.quality.settle()) return;
    cancelAnimationFrame(next);
    this.last = undefined;
  }

  /** Draws the picture, unless it would be the same as the last. Returns whether it did. */
  private draw(t: number, dt: number, moving: boolean): boolean {
    const engine = this.picture.live();
    if (!engine) return false;
    const workshop = this.mode === "workshop" ? this.workshop : undefined;
    if (this.running) this.watched += dt;
    const darkness = this.theme.tick(dt);
    const { yaw, pitch, distance, slide } = this.gestures.tick(dt);
    const scene = workshop ? [1, ...workshop.tick(dt)] : [0, t];
    const all = [...scene, darkness, yaw, pitch, distance, ...slide, this.watched, ...this.stage.tick(dt, moving)];
    const shown = all.map((value) => Math.round(value * VISIBLE)).join();
    if (shown === this.shown) return false;
    this.shown = shown;
    this.stage.set(engine);
    engine.app.set_darkness(darkness);
    engine.app.set_orbit(yaw, pitch, distance, ...slide);
    const status = workshop ? workshop.draw(engine, dt, this.watched) : engine.story(t, this.watched);
    if (engine.app.has_missed()) this.shown = "";
    this.readouts.update(status, this.stage.width, workshop ? 1 : this.clock.speed);
    this.readouts.locate(workshop ? workshop.whereabouts : { t: Math.round(10 * t) / 10 }, { yaw, pitch, distance, slide }, this.stage.quality);
    this.hertz = status.hertz;
    return true;
  }
}

loadFacts()
  .then((facts) => new Page(facts))
  .catch((reason: unknown) => {
    console.error(reason);
    notify("The page did not load completely. Please check your connection.", () => location.reload());
  });
