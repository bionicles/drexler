// Story time. The voice is the master; between its coarse updates we keep time ourselves.

import { clamp, settle } from "./ease";

/** Further apart than this, we jump to the voice instead of drifting towards it, s. */
const JUMP = 0.3;
/** How quickly small differences are smoothed away, s. */
const DRIFT = 0.5;
/** How long we wait for a voice that does not arrive before going on without it, s. */
const PATIENCE = 8;

export class StoryClock {
  /** Where we are in the story, s. */
  time = 0;
  playing = false;
  /** True while the viewer drags the scrubber: time follows their finger. */
  private held = false;
  /** False once the voice has failed to load; the story then runs without it. */
  private voiced = true;
  private waited = 0;
  private last = 0;

  constructor(
    private readonly voice: HTMLAudioElement,
    readonly duration: number,
    private readonly changed: () => void,
  ) {
    voice.addEventListener("error", () => (this.voiced = false));
    // The system can pause the voice too: a phone call, or headphones pulled out.
    voice.addEventListener("pause", () => {
      if (this.playing && !this.held && !voice.ended) this.pause();
    });
  }

  /** True when the story has been told. */
  get over(): boolean {
    return !this.playing && this.time >= this.duration;
  }

  play(): void {
    if (this.over) this.seek(0);
    this.playing = true;
    this.speak();
    this.changed();
  }

  pause(): void {
    this.playing = false;
    this.voice.pause();
    this.changed();
  }

  toggle(): void {
    if (this.playing) this.pause();
    else this.play();
  }

  /** Goes to a moment. */
  seek(time: number): void {
    this.time = clamp(time, 0, this.duration);
    if (!this.held) this.voice.currentTime = this.time;
  }

  /** Lets the viewer drag time about, in silence. */
  hold(): void {
    this.held = true;
    this.voice.pause();
  }

  release(): void {
    this.held = false;
    this.seek(this.time);
    if (this.playing) this.speak();
  }

  /** Moves on to the present frame and returns the story time. */
  tick(now: number): number {
    const dt = clamp((now - this.last) / 1000, 0, 0.25);
    this.last = now;
    if (!this.playing || this.held) return this.time;

    const heard = this.voice.currentTime;
    if (!this.voiced || this.voice.ended) {
      this.time += dt;
    } else if (this.voice.readyState >= HTMLMediaElement.HAVE_FUTURE_DATA && !this.voice.paused) {
      const drift = heard - (this.time + dt);
      this.time += dt + (Math.abs(drift) > JUMP ? drift : drift * settle(dt, DRIFT));
      this.waited = 0;
    } else if ((this.waited += dt) > PATIENCE) {
      this.voiced = false;
    }
    if (this.time >= this.duration) {
      this.time = this.duration;
      this.pause();
    }
    return this.time;
  }

  private speak(): void {
    if (!this.voiced || this.voice.ended) return;
    this.voice.play().catch((reason: unknown) => {
      // Being interrupted by a pause is normal. Anything else means there will be no voice.
      if (!(reason instanceof DOMException && reason.name === "AbortError")) this.voiced = false;
    });
  }
}
