// Turning and approaching the picture by hand. Movement carries on a little after letting go.

import { calm } from "./calm";
import { clamp, settle } from "./ease";

interface View {
  /** Extra turn and tilt, radians. */
  yaw: number;
  pitch: number;
  /** Distance multiplier. */
  distance: number;
}

const HOME: View = { yaw: 0, pitch: 0, distance: 1 };
/** Radians per CSS pixel dragged. */
const TURN = 0.006;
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
  private readonly fingers = new Map<number, { x: number; y: number }>();
  private travelled = 0;
  private lastMove = 0;
  private lastTap = { time: -Infinity, x: 0, y: 0 };

  constructor(private readonly surface: HTMLElement) {
    surface.addEventListener("pointerdown", (event) => this.down(event));
    surface.addEventListener("pointermove", (event) => this.move(event));
    surface.addEventListener("pointerup", (event) => this.up(event));
    surface.addEventListener("pointercancel", (event) => this.fingers.delete(event.pointerId));
    surface.addEventListener("wheel", (event) => this.wheel(event), { passive: false });
    surface.addEventListener("keydown", (event) => this.key(event));
  }

  /** Goes gently back to the view the story intended. */
  home(): void {
    // Unwind whole turns first, so that the way back is never longer than half a turn.
    const turns = Math.round(this.view.yaw / (2 * Math.PI)) * 2 * Math.PI;
    this.view.yaw -= turns;
    this.aim = { ...HOME };
    this.speed = { yaw: 0, pitch: 0 };
    this.returning = true;
  }

  tick(dt: number): View {
    if (!this.fingers.size) {
      this.turn(this.speed.yaw * dt, this.speed.pitch * dt);
      const lost = calm.matches ? 1 : settle(dt, COAST);
      this.speed.yaw -= this.speed.yaw * lost;
      this.speed.pitch -= this.speed.pitch * lost;
    }
    const share = settle(dt, this.returning ? RETURN : FOLLOW);
    this.view.yaw += (this.aim.yaw - this.view.yaw) * share;
    this.view.pitch += (this.aim.pitch - this.view.pitch) * share;
    this.view.distance *= (this.aim.distance / this.view.distance) ** share;
    return this.view;
  }

  private turn(yaw: number, pitch: number): void {
    this.aim.yaw += yaw;
    this.aim.pitch = clamp(this.aim.pitch + pitch, -0.45, 1.2);
  }

  private approach(factor: number): void {
    this.returning = false;
    this.aim.distance = clamp(this.aim.distance * factor, 0.35, 2.5);
  }

  private down(event: PointerEvent): void {
    this.surface.setPointerCapture(event.pointerId);
    if (!this.fingers.size) this.travelled = 0;
    this.fingers.set(event.pointerId, { x: event.clientX, y: event.clientY });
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
      this.home();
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
    const actions: Record<string, () => void> = {
      ArrowLeft: () => this.turn(0.15, 0),
      ArrowRight: () => this.turn(-0.15, 0),
      ArrowUp: () => this.turn(0, 0.1),
      ArrowDown: () => this.turn(0, -0.1),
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
