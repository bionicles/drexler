// The timeline: one segment per chapter, dragged with a finger or moved with the keys.

import type { StoryClock } from "./clock";
import { find, make, write } from "./dom";
import { clamp } from "./ease";
import type { Chapter } from "./engine";
import { spokenTime, minutes } from "./format";

/** Short labels leave room for the full chapter names in the contents. */
const SHORT: Record<string, string> = {
  button: "Start", build: "Assembly", dive: "Scale", blocks: "Blocks", works: "Presses",
  mill: "Atoms", molecules: "Sorting", heat: "Cooling", recycle: "Reuse", materials: "Materials", real: "Evidence",
};

/** What one press of an arrow key moves, s. */
const STEP = 5;

export class Scrubber {
  private readonly slider = find("#scrubber");
  private readonly title = find("#chapter");
  private readonly time = find("#time");
  private readonly segments: HTMLElement[];
  private shown = -1;

  /** `moved` is called whenever the viewer goes to another moment. */
  constructor(
    private readonly chapters: Chapter[],
    private readonly clock: StoryClock,
    private readonly moved: () => void,
  ) {
    this.segments = chapters.map((chapter, index) => {
      const segment = make("div.segment", {}, make("div.bar", {}, make("i", {})), make("span.name", { title: chapter.title }, SHORT[chapter.id] ?? chapter.title));
      segment.style.flexGrow = String(this.end(index) - chapter.start);
      return segment;
    });
    this.slider.append(...this.segments);
    this.slider.setAttribute("aria-valuemax", String(Math.round(clock.duration)));
    this.slider.addEventListener("pointerdown", (event) => this.grab(event));
    this.slider.addEventListener("keydown", (event) => this.key(event));
  }

  /** Index of the chapter playing at `t`. */
  chapterAt(t: number): number {
    return Math.max(0, this.chapters.findLastIndex((chapter) => chapter.start <= t));
  }

  update(t: number): void {
    // The bars move by less than a pixel in a tenth of a second.
    const tenth = Math.round(t * 10);
    if (tenth === this.shown) return;
    this.shown = tenth;
    const current = this.chapterAt(t);
    this.segments.forEach((segment, index) => {
      const { start } = this.chapters[index]!;
      segment.style.setProperty("--done", String(clamp((t - start) / (this.end(index) - start), 0, 1)));
      segment.classList.toggle("current", index === current);
    });
    this.slider.style.setProperty("--at", `${this.position(t)}px`);
    const { title } = this.chapters[current]!;
    write(this.title, title);
    write(this.time, `${minutes(t / this.clock.speed)} / ${minutes(this.clock.duration / this.clock.speed)}`);
    this.slider.setAttribute("aria-valuenow", String(Math.round(t)));
    this.slider.setAttribute("aria-valuetext", `${spokenTime(t / this.clock.speed)}, ${title}`);
  }

  /** Redraws even if time has not moved, for when the page changes shape. */
  refresh(): void {
    this.shown = -1;
  }

  private end(index: number): number {
    return this.chapters[index + 1]?.start ?? this.clock.duration;
  }

  /** Where `t` lies along the slider, px. The gaps between segments take up room but no time. */
  private position(t: number): number {
    const index = this.chapterAt(t);
    const segment = this.segments[index]!;
    const { start } = this.chapters[index]!;
    return segment.offsetLeft + segment.offsetWidth * ((t - start) / (this.end(index) - start));
  }

  private timeAt(clientX: number): number {
    const x = clientX - this.slider.getBoundingClientRect().left;
    const index = Math.max(0, this.segments.findLastIndex((segment) => segment.offsetLeft <= x));
    const { offsetLeft, offsetWidth } = this.segments[index]!;
    const { start } = this.chapters[index]!;
    return start + (this.end(index) - start) * clamp((x - offsetLeft) / offsetWidth, 0, 1);
  }

  private grab(event: PointerEvent): void {
    if (event.button !== 0) return;
    this.slider.setPointerCapture(event.pointerId);
    this.slider.classList.add("held");
    this.clock.hold();
    const move = (event: PointerEvent) => {
      this.clock.seek(this.timeAt(event.clientX));
      this.moved();
    };
    move(event);
    const done = new AbortController();
    const { signal } = done;
    const release = () => {
      done.abort();
      this.slider.classList.remove("held");
      this.clock.release();
    };
    this.slider.addEventListener("pointermove", move, { signal });
    this.slider.addEventListener("pointerup", release, { signal });
    this.slider.addEventListener("pointercancel", release, { signal });
  }

  /** Arrows step, page keys change chapter, home and end go to the ends. */
  private key(event: KeyboardEvent): void {
    const t = this.clock.time;
    const chapter = this.chapterAt(t);
    const targets: Record<string, number | undefined> = {
      ArrowLeft: t - STEP,
      ArrowDown: t - STEP,
      ArrowRight: t + STEP,
      ArrowUp: t + STEP,
      PageUp: this.end(chapter),
      // Near the start of a chapter, go to the one before.
      PageDown: this.chapters[t - this.chapters[chapter]!.start > 2 ? chapter : chapter - 1]?.start ?? 0,
      Home: 0,
      End: this.clock.duration,
    };
    const target = targets[event.key];
    if (target === undefined || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    this.clock.seek(target);
    this.moved();
  }
}
