// How finely to draw: as fine as the device can manage smoothly, changing as seldom as possible.

/** Internal pixels per canvas pixel, along each side. */
const LADDER = [0.5, 0.6, 0.7, 0.85, 1, 1.25, 1.5, 2];
/** Internal pixels per CSS pixel to begin with. Above this, outlines stop getting visibly better. */
const FINE = 2.6;
/** Most internal pixels to begin with, whatever the screen. */
const BUDGET = 6e6;
/** Length of one measurement, ms. */
const WINDOW = 1200;
/** No frame counts as longer than this, ms. */
const STALL = 250;
/** How long most screens show a picture, ms, and how long where a battery saver holds every page back. */
const USUAL = 1000 / 60;
const HELD = 1000 / 30;
/** An average frame is too slow if it takes this many times as long as the screen shows it. */
const SLOW = 1.26;
/** How finely to draw chambers in chambers: as we begin, and after each step down. */
const CHAMBERS = [1, 0.5, 0];
/** Good measurements needed before we dare to draw more finely again: at first, and at most. */
const CONFIDENT = 8;
const WARY = 64;

export class Quality {
  /** The highest rung for this canvas, and how far below it we are. */
  private first = -1;
  private down = 0;
  /** How long the screen shows a picture, ms. */
  private screen = USUAL;
  private frames = 0;
  private elapsed = 0;
  private longest = 0;
  private good = 0;
  /** How many good measurements the next step up needs: twice as many each time that a step up was too much. */
  private patience = CONFIDENT;
  private raised = false;
  /** How far down we were when frames came at a steady 30 a second, while we see if drawing less helps. */
  private saver: number | undefined;
  /** Whether nothing moves, so that one picture may take its time. */
  private still = false;
  /** Pictures a second in the last measurement, for anyone who reports a slow device. */
  rate = 0;

  /** Fits a canvas of `width` × `height` pixels. What the device can take of it is still what we found out. */
  fit(width: number, height: number, density: number): void {
    const first = rungBelow(Math.min(FINE / density, Math.sqrt(BUDGET / (width * height))));
    if (first === this.first) return;
    this.first = first;
    this.move(Math.min(this.down, first));
  }

  /** Small chambers are the first to go, for there are thousands. */
  get fineness(): number {
    return CHAMBERS[this.below] ?? 0;
  }

  get scale(): number {
    return LADDER[this.first - this.below]!;
  }

  /** How far below the highest rung we draw. */
  private get below(): number {
    return this.still ? 0 : this.down;
  }

  /** Something moves, so pictures have to come fast again. */
  stir(): void {
    this.still = false;
  }

  /** Nothing moves any more. Returns whether the last picture is worth drawing again, as finely as we can. */
  settle(): boolean {
    const isRough = this.below > 0;
    this.still = true;
    return isRough;
  }

  /** Takes note of one frame's length, ms. */
  sample(ms: number): void {
    // A picture that may take its time says nothing about how fast others would come.
    if (this.still) return;
    const length = Math.min(ms, STALL);
    this.frames += 1;
    this.elapsed += length;
    this.longest = Math.max(this.longest, length);
    if (this.elapsed < WINDOW) return;
    // One long frame may be the browser doing something else. More than one is a device in trouble.
    const average = (this.elapsed - this.longest) / (this.frames - 1);
    this.rate = Math.round(1000 / average);
    this.rest();
    this.judge(average);
  }

  /** Forgets a measurement half done, when pictures stop following each other. */
  rest(): void {
    this.frames = this.elapsed = this.longest = 0;
  }

  /** A cut in the picture hides a change of sharpness, so this is the time to try for more. */
  cut(): void {
    if (this.good < this.patience || !this.down) return;
    this.raised = true;
    this.move(this.down - 1);
  }

  private judge(average: number): void {
    // Battery savers hold every page to 30 frames a second. Drawing less cannot change that.
    const held = Math.abs(average - HELD) < 0.7;
    if (held && this.saver !== undefined) {
      this.screen = HELD;
      this.move(this.saver);
      this.saver = undefined;
      return;
    }
    this.saver = undefined;
    if (average < 0.8 * HELD) this.screen = USUAL;
    if (average <= SLOW * this.screen) {
      this.good += 1;
      return;
    }
    if (this.down === this.first) return;
    if (held) this.saver = this.down;
    if (this.raised) this.patience = Math.min(2 * this.patience, WARY);
    this.raised = false;
    // The work grows with the number of pixels, which is the square of the scale.
    const wanted = rungBelow(this.scale * Math.sqrt(this.screen / average));
    this.move(Math.max(this.down + 1, this.first - wanted));
  }

  private move(down: number): void {
    this.down = down;
    this.good = 0;
    this.rest();
    // For anyone looking into speed: this shows up in the browser's performance log.
    performance.mark(`drawing scale ${this.scale}`);
  }
}

/** The highest rung that is no finer than `scale`. */
function rungBelow(scale: number): number {
  return Math.max(0, LADDER.findLastIndex((rung) => rung <= scale * 1.02));
}
