// Turning, sliding and approaching the picture by hand. Movement carries on a little after letting go.

import { calm } from "./calm";
import { clamp, settle } from "./ease";

/** Where to look instead of at the middle of the scene: a direction in it, times the usual distance of the eye. */
export type Slide = [x: number, y: number, z: number];

export interface View {
  /** Extra turn and tilt, radians. */
  yaw: number;
  pitch: number;
  /** Distance multiplier. */
  distance: number;
  slide: Slide;
}

/** What only the picture can answer. */
interface Picture {
  /** How the look has to slide for the scene to follow a finger by so many CSS pixels. */
  followed(dx: number, dy: number): Slide;
  /** Goes to whatever is at this place of the window, if one can. */
  leap(x: number, y: number): boolean;
}

interface Finger {
  x: number;
  y: number;
  /** Whether it slides the picture instead of turning it. */
  slides: boolean;
}

const HOME: Readonly<View> = { yaw: 0, pitch: 0, distance: 1, slide: [0, 0, 0] };
/** Radians per CSS pixel dragged. */
const TURN = 0.006;
/** What one press of an arrow key slides, CSS px. */
const STEP = 60;
/** The furthest one can slide away. */
const FURTHEST = 0.7;
/** How long the picture takes to catch up with a finger, to coast, and to return home, s. */
const FOLLOW = 0.05;
const COAST = 0.35;
const RETURN = 0.6;
/** Two taps this close together count as a double tap, ms and px. */
const DOUBLE = { time: 320, distance: 30 };

export class Gestures {
  /** What the picture shows now; eases towards `aim`. */
  readonly view: View = { ...HOME };
  private aim: View = { ...HOME };
  private speed = { yaw: 0, pitch: 0 };
  private returning = false;
  private readonly fingers = new Map<number, Finger>();
  private travelled = 0;
  private lastMove = 0;
  private lastTap = { time: -Infinity, x: 0, y: 0 };

  constructor(
    private readonly surface: HTMLElement,
    private readonly picture: Picture,
  ) {
    surface.addEventListener("pointerdown", (event) => this.down(event));
    surface.addEventListener("pointermove", (event) => this.move(event));
    surface.addEventListener("pointerup", (event) => this.up(event));
    surface.addEventListener("pointercancel", (event) => this.fingers.delete(event.pointerId));
    surface.addEventListener("wheel", (event) => this.wheel(event), { passive: false });
    surface.addEventListener("keydown", (event) => this.key(event));
    // The right button slides.
    surface.addEventListener("contextmenu", (event) => event.preventDefault());
  }

  /** Goes gently back to the view the story intended. `from` is how far the scene has just been moved under the eye. */
  home(from: Slide = [0, 0, 0]): void {
    // Unwind whole turns first, so that the way back is never longer than half a turn.
    const turns = Math.round(this.view.yaw / (2 * Math.PI)) * 2 * Math.PI;
    this.view.yaw -= turns;
    this.view.slide = sum(this.view.slide, from);
    this.aim = { ...HOME };
    this.speed = { yaw: 0, pitch: 0 };
    this.returning = true;
  }

  /** Whether the viewer has moved away from there, by more than an accident. */
  get isAway(): boolean {
    const { yaw, pitch, distance, slide } = this.aim;
    return Math.hypot(yaw, pitch) > 0.05 || Math.abs(Math.log(distance)) > 0.05 || Math.hypot(...slide) > 0.02;
  }

  tick(dt: number): View {
    if (!this.fingers.size) {
      this.turn(this.speed.yaw * dt, this.speed.pitch * dt);
      const lost = calm.matches ? 1 : settle(dt, COAST);
      this.speed.yaw -= this.speed.yaw * lost;
      this.speed.pitch -= this.speed.pitch * lost;
    }
    const { view, aim } = this;
    const share = settle(dt, this.returning ? RETURN : FOLLOW);
    view.yaw += (aim.yaw - view.yaw) * share;
    view.pitch += (aim.pitch - view.pitch) * share;
    view.distance *= (aim.distance / view.distance) ** share;
    view.slide = sum(view.slide, scaled(sum(aim.slide, scaled(view.slide, -1)), share));
    return view;
  }

  private turn(yaw: number, pitch: number): void {
    this.aim.yaw += yaw;
    this.aim.pitch = clamp(this.aim.pitch + pitch, -0.45, 1.2);
  }

  private approach(factor: number): void {
    this.returning = false;
    this.aim.distance = clamp(this.aim.distance * factor, 0.35, 2.5);
  }

  private slide(dx: number, dy: number): void {
    const slide = sum(this.aim.slide, this.picture.followed(dx, dy));
    this.aim.slide = scaled(slide, Math.min(1, FURTHEST / Math.hypot(...slide)) || 0);
  }

  private down(event: PointerEvent): void {
    this.surface.setPointerCapture(event.pointerId);
    if (!this.fingers.size) this.travelled = 0;
    const slides = event.button > 0 || event.shiftKey;
    this.fingers.set(event.pointerId, { x: event.clientX, y: event.clientY, slides });
    this.speed = { yaw: 0, pitch: 0 };
    this.lastMove = event.timeStamp;
  }

  private move(event: PointerEvent): void {
    const finger = this.fingers.get(event.pointerId);
    if (!finger) return;
    const other = [...this.fingers].find(([id]) => id !== event.pointerId)?.[1];
    const apart = other && Math.hypot(finger.x - other.x, finger.y - other.y);
    const [dx, dy] = [event.clientX - finger.x, event.clientY - finger.y];
    [finger.x, finger.y] = [event.clientX, event.clientY];
    this.travelled += Math.hypot(dx, dy);
    this.returning = false;
    if (other && apart) {
      this.approach(apart / Math.max(1, Math.hypot(finger.x - other.x, finger.y - other.y)));
      // The middle between two fingers moves half as far as either of them.
      this.slide(0.5 * dx, 0.5 * dy);
      return;
    }
    if (finger.slides) {
      this.slide(dx, dy);
      return;
    }
    this.turn(-dx * TURN, dy * TURN);
    // Remember how fast the finger went, averaged over the last few moves.
    const dt = Math.max(1, event.timeStamp - this.lastMove) / 1000;
    this.lastMove = event.timeStamp;
    const share = settle(dt, 0.04);
    this.speed.yaw += ((-dx * TURN) / dt - this.speed.yaw) * share;
    this.speed.pitch += ((dy * TURN) / dt - this.speed.pitch) * share;
  }

  private up(event: PointerEvent): void {
    this.fingers.delete(event.pointerId);
    // A finger that rested before lifting, or the end of a pinch, should not throw the picture.
    if (this.fingers.size || event.timeStamp - this.lastMove > 80) this.speed = { yaw: 0, pitch: 0 };
    if (this.travelled > 8 || this.fingers.size) return;
    const { timeStamp: time, clientX: x, clientY: y } = event;
    const near = Math.hypot(x - this.lastTap.x, y - this.lastTap.y) < DOUBLE.distance;
    if (near && time - this.lastTap.time < DOUBLE.time) {
      if (!this.picture.leap(x, y)) this.home();
      this.lastTap.time = -Infinity;
    } else {
      this.lastTap = { time, x, y };
    }
  }

  private wheel(event: WheelEvent): void {
    event.preventDefault();
    // Pinching on a trackpad arrives as small wheel steps with the control key held.
    const pixels = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? event.deltaY * 16 : event.deltaY;
    this.approach(Math.exp(clamp(pixels, -120, 120) * (event.ctrlKey ? 0.01 : 0.0015)));
  }

  private key(event: KeyboardEvent): void {
    // With shift, one looks to that side, so the scene goes the other way.
    const arrow = (dx: number, dy: number) => () =>
      event.shiftKey ? this.slide(-dx * STEP, -dy * STEP) : this.turn(-dx * 0.15, -dy * 0.1);
    const actions: Record<string, () => void> = {
      ArrowLeft: arrow(-1, 0),
      ArrowRight: arrow(1, 0),
      ArrowUp: arrow(0, -1),
      ArrowDown: arrow(0, 1),
      "+": () => this.approach(0.85),
      "=": () => this.approach(0.85),
      "-": () => this.approach(1 / 0.85),
      "0": () => this.home(),
    };
    const action = actions[event.key];
    if (!action || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    this.returning = false;
    action();
  }
}

function sum(a: Slide, b: Slide): Slide {
  return [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
}

function scaled(a: Slide, factor: number): Slide {
  return [a[0] * factor, a[1] * factor, a[2] * factor];
}
