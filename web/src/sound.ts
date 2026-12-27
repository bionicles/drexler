// The pace of the machines, very quietly: one tick for each cycle that the label on the picture counts. As we shrink, the
// ticks run together into a purr, then a tone, then rise out of hearing. They stand for the rate, not for single contacts.

import { clamp } from "./ease";

/** Loudest the layer may be. The voice peaks near 1. */
const LOUDNESS = 0.05;
/** Ticks blend into a tone between these rates, Hz. */
const BLEND = [14, 40] as const;
/** The tone fades between these pitches, well before it could annoy, Hz. */
const FADE = [900, 9000] as const;
/** Ticks are booked this far ahead, s, so that a slow frame does not disturb the rhythm. */
const AHEAD = 0.12;

export class Sound {
  private context: AudioContext | undefined;
  private master!: GainNode;
  private tone!: OscillatorNode;
  private toneGain!: GainNode;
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
    this.toneGain = new GainNode(context, { gain: 0 });
    this.toneGain.connect(this.master);
    this.tone = new OscillatorNode(context, { periodicWave: purr(context) });
    this.tone.connect(this.toneGain);
    this.tone.start();
    this.tick = tock(context);
  }

  /** Follows the machines on screen. `playing` is false while the picture is paused. */
  update(hertz: number | null, playing: boolean): void {
    const { context } = this;
    if (!context) return;
    const now = context.currentTime;
    const audible = playing && !this.muted && hertz !== null;
    this.master.gain.setTargetAtTime(audible ? LOUDNESS : 0, now, 0.15);
    if (!audible) {
      this.next = 0;
      return;
    }
    const blend = between(hertz, BLEND);
    this.tone.frequency.setTargetAtTime(Math.min(hertz, 20_000), now, 0.12);
    this.toneGain.gain.setTargetAtTime(0.5 * blend * (1 - between(hertz, FADE)), now, 0.12);
    if (blend < 1) this.book(context, hertz, 1 - blend);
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

/** How far `value` has gone from one frequency to another, by ear: 0 to 1. */
function between(value: number, [low, high]: readonly [number, number]): number {
  return clamp(Math.log(value / low) / Math.log(high / low), 0, 1);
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

/** A wave with gently falling harmonics, so that even a slow purr can be heard on a phone. */
function purr(context: AudioContext): PeriodicWave {
  const cosines = Float32Array.from({ length: 24 }, (_, n) => (n ? Math.exp(-n / 6) : 0));
  return context.createPeriodicWave(cosines, new Float32Array(cosines.length));
}
