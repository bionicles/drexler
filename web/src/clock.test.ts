import { expect, test } from "bun:test";
import { StoryClock } from "./clock";

const FRAME = 1 / 60;

/** A voice whose file arrives when the test says so. */
class Voice extends EventTarget {
  currentTime = 0;
  duration = NaN;
  readyState = 0;
  paused = true;
  ended = false;
  error: object | null = null;
  loads = 0;
  playbackRate = 1;
  defaultPlaybackRate = 1;

  async play(): Promise<void> {
    this.paused = false;
  }
  pause(): void {
    if (this.paused) return;
    this.paused = true;
    this.dispatchEvent(new Event("pause"));
  }
  load(): void {
    this.loads += 1;
    this.error = null;
  }
  arrive(): void {
    [this.readyState, this.duration] = [4, 100];
  }
}

function story() {
  const voice = new Voice();
  const clock = new StoryClock(voice as unknown as HTMLAudioElement, 100, () => undefined);
  /** Plays on. The voice speaks whenever it can, as a browser's does. */
  const run = (seconds: number) => {
    for (let t = 0; t < seconds; t += FRAME) {
      if (!voice.paused && voice.readyState >= 3) voice.currentTime += FRAME * voice.playbackRate;
      clock.tick(FRAME);
    }
  };
  return { voice, clock, run };
}

test("the story follows the voice", () => {
  const { voice, clock, run } = story();
  voice.arrive();
  clock.play();
  run(5);
  expect(Math.abs(clock.time - voice.currentTime)).toBeLessThan(0.05);
});

test("at three times the speed, the story still follows the voice, also when it changes on the way", () => {
  const { voice, clock, run } = story();
  voice.arrive();
  clock.speed = 3;
  clock.play();
  run(5);
  expect(clock.time).toBeCloseTo(15, 0);
  expect(Math.abs(clock.time - voice.currentTime)).toBeLessThan(0.15);
  clock.speed = 1;
  run(5);
  expect(clock.time).toBeCloseTo(20, 0);
  expect(Math.abs(clock.time - voice.currentTime)).toBeLessThan(0.05);
});

test("after a jump, the picture is with the voice at once, and later it never jerks", () => {
  const { voice, clock, run } = story();
  voice.arrive();
  clock.speed = 1.5;
  clock.play();
  run(3);
  clock.seek(50);
  // The voice starts a little ahead.
  voice.currentTime += 0.2;
  run(2 * FRAME);
  expect(Math.abs(clock.time - voice.currentTime)).toBeLessThan(0.06);
  run(3);
  voice.currentTime += 0.2;
  const before = clock.time;
  run(FRAME);
  expect(clock.time - before).toBeLessThan(0.05);
});

test("a voice that arrives late is never heard beside the wrong picture", () => {
  const { voice, clock, run } = story();
  clock.play();
  run(8.1);
  expect(clock.time).toBeLessThan(0.2);
  run(5);
  expect(clock.playing).toBe(true);
  expect(voice.paused).toBe(true);
  const alone = clock.time;
  expect(alone).toBeGreaterThan(4);
  voice.arrive();
  for (let i = 0; i < 600; i++) {
    run(FRAME);
    if (!voice.paused) expect(Math.abs(clock.time - voice.currentTime)).toBeLessThan(0.3);
  }
  expect(voice.paused).toBe(false);
  expect(clock.time).toBeGreaterThan(alone + 9);
});

test("a voice that never arrives does not hold up the story", () => {
  const { voice, clock, run } = story();
  clock.play();
  run(30);
  expect(clock.time).toBeGreaterThan(20);
  expect(voice.paused).toBe(true);
});

test("the story goes on without a voice, and asks for it again at the next start", () => {
  const { voice, clock, run } = story();
  voice.error = {};
  voice.dispatchEvent(new Event("error"));
  clock.play();
  run(3);
  expect(clock.time).toBeCloseTo(3, 1);
  expect(voice.loads).toBe(1);
});

test("when the system stops the voice, the story stops too", () => {
  const { voice, clock, run } = story();
  voice.arrive();
  clock.play();
  run(1);
  voice.pause();
  expect(clock.playing).toBe(false);
});
