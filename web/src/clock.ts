// Story time. The voice is the master; between its coarse updates we keep time ourselves.

import { clamp, settle } from "./ease";

/** Further apart than this, we jump to the voice instead of drifting towards it, s at normal speed. */
const JUMP = 0.3;
/** The same just after a start or a jump, when nobody has got used to the pace yet, and for how long that is, s. */
const FRESH = { jump: 0.04, lasts: 1 };
/** How quickly small differences are smoothed away, s. */
const DRIFT = 0.5;
/** How long we wait for a voice that does not arrive before going on without it, s. */
const PATIENCE = 8;
/** How far ahead of the story a late voice is sent, to load there and join in when the story comes by, s. */
const AHEAD = 4;
/** `HTMLMediaElement.HAVE_FUTURE_DATA`: it can play from here. */
const READY = 3;

/** Whether the voice leads, has fallen behind and is silent until it can join in again, or cannot be had at all. */
type Voice = "leads" | "late" | "gone";

export class StoryClock {
  /** Where we are in the story, s. */
  time = 0;
  playing = false;
  /** True while the viewer drags the scrubber: time follows their finger. */
  private held = false;
  private state: Voice = "leads";
  private waited = 0;
  /** How long the voice has led since the last start or jump, s. */
  private led = 0;
  private rate = 1;

  constructor(
    private readonly voice: HTMLAudioElement,
    readonly duration: number,
    private readonly changed: () => void,
  ) {
    voice.addEventListener("error", () => (this.state = "gone"));
    // The system can pause the voice too: a phone call, or headphones pulled out.
    voice.addEventListener("pause", () => {
      if (this.playing && this.state === "leads" && !this.held && !voice.ended) this.pause();
    });
  }

  /** How many times faster than it was recorded the story is told. The voice keeps its pitch. */
  get speed(): number {
    return this.rate;
  }

  set speed(speed: number) {
    this.rate = speed;
    // The second is what it goes back to when its file is loaded again.
    this.voice.playbackRate = this.voice.defaultPlaybackRate = speed;
  }

  /** True when the story has been told. */
  get over(): boolean {
    return !this.playing && this.time >= this.duration;
  }

  play(): void {
    if (this.over) this.seek(0);
    // Another try may have better luck. The story does not wait for it.
    if (this.state === "gone") {
      if (this.voice.error) this.voice.load();
      this.state = "late";
    }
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
    this.led = 0;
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

  /** Moves on by a frame of `seconds` and returns the story time. */
  tick(seconds: number): number {
    if (!this.playing || this.held) return this.time;
    const passed = clamp(seconds, 0, 0.25);
    const { voice, rate } = this;
    const dt = passed * rate;
    if (this.state !== "leads" || voice.ended) {
      this.time += dt;
      if (this.state === "late") this.meet();
    } else if (voice.readyState >= READY && !voice.paused) {
      const drift = voice.currentTime - (this.time + dt);
      const far = this.led < FRESH.lasts ? FRESH.jump : JUMP;
      this.time += dt + (Math.abs(drift) > far * rate ? drift : drift * settle(passed, DRIFT));
      this.led += passed;
      this.waited = 0;
    } else if ((this.waited += passed) > PATIENCE) {
      // From here on, only we may start it. Otherwise it would begin to speak whenever it arrives.
      this.state = "late";
      voice.pause();
    }
    if (this.time >= this.duration) {
      this.time = this.duration;
      this.pause();
    }
    return this.time;
  }

  /** Lets a late voice join in if it is ready when the story comes by. If not, sends it further ahead. */
  private meet(): void {
    const { voice, time, rate } = this;
    if (time < voice.currentTime) return;
    if (voice.readyState >= READY && time - voice.currentTime < JUMP * rate) {
      this.state = "leads";
      this.waited = 0;
      this.speak();
    } else if (!(time + AHEAD * rate > voice.duration)) {
      voice.currentTime = time + AHEAD * rate;
    }
  }

  private speak(): void {
    if (this.state !== "leads" || this.voice.ended) return;
    this.led = 0;
    this.voice.play().catch((reason: unknown) => {
      // Being interrupted by a pause is normal. Anything else means there will be no voice.
      if (!(reason instanceof DOMException && reason.name === "AbortError")) this.state = "gone";
    });
  }
}
