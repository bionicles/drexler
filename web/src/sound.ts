// The pace of the large machines, very quietly: one tick for each cycle that the label on the picture counts. As we shrink, the
// ticks come faster and fade away, before they run together into a buzz. They stand for the rate, not for single contacts.

import { clamp } from "./ease";

/** Loudest the layer may be. The voice peaks near 1. */
const LOUDNESS = 0.05;
/** Ticks fade away between these rates, Hz. From some 20 on, one would hear a tone, and that would only annoy. */
const FADE = [5, 15] as const;
/** Ticks are booked this far ahead, s, so that a slow frame does not disturb the rhythm. */
const AHEAD = 0.12;

export class Sound {
  private context: AudioContext | undefined;
  private master!: GainNode;
  private tick!: AudioBuffer;
  private next = 0;
  muted = false;

  /** Browsers allow sound only after a tap, so call this from one. */
  unlock(): void {
    if (this.context) {
      void this.context.resume();
      return;
    }
    const context = (this.context = new AudioContext());
    this.master = new GainNode(context, { gain: 0 });
    this.master.connect(context.destination);
    this.tick = tock(context);
  }

  /** Follows the machines on screen. `playing` is false while the picture is paused. */
  update(hertz: number | null, playing: boolean): void {
    const { context } = this;
    if (!context) return;
    const now = context.currentTime;
    const loud = playing && !this.muted && hertz !== null ? loudness(hertz) : 0;
    this.master.gain.setTargetAtTime(loud > 0 ? LOUDNESS : 0, now, 0.15);
    if (loud > 0) this.book(context, hertz!, loud);
    else this.next = 0;
  }

  private book(context: AudioContext, hertz: number, loudness: number): void {
    const now = context.currentTime;
    // Never wait longer than one cycle at the present rate.
    if (this.next < now) this.next = now + 0.02;
    this.next = Math.min(this.next, now + 1 / hertz);
    for (; this.next < now + AHEAD; this.next += 1 / hertz) {
      const source = new AudioBufferSourceNode(context, { buffer: this.tick });
      source.connect(new GainNode(context, { gain: loudness })).connect(this.master);
      source.start(this.next);
    }
  }
}

/** How loud the ticks are at so many a second, 0 to 1. By ear: every doubling counts the same. */
export function loudness(hertz: number): number {
  const [low, high] = FADE;
  return 1 - clamp(Math.log(hertz / low) / Math.log(high / low), 0, 1);
}

/** A soft wooden tock: two short, falling partials. */
function tock(context: AudioContext): AudioBuffer {
  const rate = context.sampleRate;
  const buffer = context.createBuffer(1, Math.ceil(0.09 * rate), rate);
  const samples = buffer.getChannelData(0);
  for (let i = 0; i < samples.length; i++) {
    const t = i / rate;
    const partial = (pitch: number, decay: number) => Math.sin(2 * Math.PI * pitch * t) * Math.exp(-t / decay);
    samples[i] = Math.min(1, t / 0.001) * (0.7 * partial(620, 0.014) + 0.3 * partial(1480, 0.006));
  }
  return buffer;
}
