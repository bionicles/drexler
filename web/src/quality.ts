// How finely to draw: as fine as the device can manage smoothly, changing as seldom as possible.

/** Internal pixels per canvas pixel, along each side. */
const LADDER = [0.5, 0.6, 0.7, 0.85, 1, 1.25, 1.5, 2];
/** Internal pixels per CSS pixel to begin with. Above this, outlines stop getting visibly better. */
const FINE = 2.6;
/** Most internal pixels to begin with, whatever the screen. */
const BUDGET = 6e6;
/** Length of one measurement, ms. */
const WINDOW = 1200;
/** An average frame longer than this is too slow, ms. */
const SLOW = 21;
/** What we aim for when it is, ms. */
const SMOOTH = 1000 / 60;
/** How finely to draw chambers in chambers: as we begin, and after each step down. */
const CHAMBERS = [1, 0.5, 0];
/** Good measurements needed in a row before we dare to draw more finely again. */
const CONFIDENT = 8;

export class Quality {
  private step = 0;
  /** Where we began. */
  private first = 0;
  /** Highest step not yet shown to be too much. */
  private ceiling = 0;
  private frames = 0;
  private elapsed = 0;
  private good = 0;
  /** The step we left because frames came at a steady 30 a second, while we see if that helped. */
  private saver: number | undefined;
  private settled = false;

  /** Chooses where to begin for a canvas of `width` × `height` pixels. */
  begin(width: number, height: number, density: number): void {
    this.ceiling = this.stepBelow(Math.min(FINE / density, Math.sqrt(BUDGET / (width * height))));
    this.first = this.ceiling;
    this.move(this.ceiling);
  }

  /** Small chambers are the first to go, for there are thousands. */
  get fineness(): number {
    return CHAMBERS[this.first - this.step] ?? 0;
  }

  get scale(): number {
    return LADDER[this.step]!;
  }

  /** Takes note of one frame's length, ms. */
  sample(ms: number): void {
    // Long gaps are the browser doing something else.
    if (ms > 250 || this.settled) return;
    this.frames += 1;
    this.elapsed += ms;
    if (this.elapsed < WINDOW) return;
    const average = this.elapsed / this.frames;
    this.frames = this.elapsed = 0;
    this.judge(average);
  }

  /** A cut in the picture hides a change of sharpness, so this is the time to try for more. */
  cut(): void {
    if (!this.settled && this.good >= CONFIDENT && this.step < this.ceiling) this.move(this.step + 1);
  }

  private judge(average: number): void {
    // Battery savers hold every page to 30 frames a second. Drawing less cannot change that.
    const held = Math.abs(average - 1000 / 30) < 0.7;
    if (held && this.saver !== undefined) {
      this.move(this.saver);
      this.settled = true;
      return;
    }
    this.saver = undefined;
    if (average <= SLOW) {
      this.good += 1;
    } else if (this.step > 0) {
      if (held) this.saver = this.step;
      this.ceiling = this.step - 1;
      // The work grows with the number of pixels, which is the square of the scale.
      this.move(Math.min(this.ceiling, this.stepBelow(this.scale * Math.sqrt(SMOOTH / average))));
    }
  }

  /** The highest step that is no finer than `scale`. */
  private stepBelow(scale: number): number {
    return Math.max(0, LADDER.findLastIndex((rung) => rung <= scale * 1.02));
  }

  private move(step: number): void {
    this.step = step;
    this.good = this.frames = this.elapsed = 0;
    // For anyone looking into speed: this shows up in the browser's performance log.
    performance.mark(`drawing scale ${this.scale}`);
  }
}
