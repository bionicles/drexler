import { expect, test } from "bun:test";
import { Quality } from "./quality";

/** Plays `seconds` of frames whose length depends on the scale. */
function play(quality: Quality, seconds: number, length: (scale: number) => number): void {
  for (let t = 0; t < seconds * 1000; ) {
    const ms = length(quality.scale);
    quality.sample(ms);
    t += ms;
  }
}

/** Plays light scenes with a cut after every twelve seconds. */
function light(quality: Quality, cuts: number): void {
  for (let i = 0; i < cuts; i++) {
    play(quality, 12, () => 16.7);
    quality.cut();
  }
}

function phone(): Quality {
  const quality = new Quality();
  quality.fit(1170, 2532, 3);
  return quality;
}

test("a fast device stays where it began", () => {
  const quality = phone();
  play(quality, 60, () => 16.7);
  quality.cut();
  expect(quality.scale).toBe(0.85);
});

test("a slow device soon draws less, and stays smooth", () => {
  const quality = phone();
  play(quality, 5, (scale) => 60 * scale * scale);
  expect(60 * quality.scale ** 2).toBeLessThan(21);
  expect(quality.rate).toBeCloseTo(1000 / (60 * quality.scale ** 2), -1);
});

test("after a heavy scene it recovers, but only at cuts", () => {
  const quality = phone();
  play(quality, 5, () => 60);
  expect(quality.scale).toBe(0.5);
  play(quality, 60, () => 16.7);
  expect(quality.scale).toBe(0.5);
  light(quality, 6);
  expect(quality.scale).toBe(0.85);
});

test("the more often a finer picture was too much, the longer it waits before trying again", () => {
  const quality = phone();
  let tries = 0;
  for (let i = 0; i < 40; i++) {
    const before = quality.scale;
    light(quality, 1);
    if (quality.scale > before) tries += 1;
    // Anything finer than the coarsest picture is too much for this one.
    play(quality, 3, (scale) => (scale > 0.5 ? 60 : 16.7));
  }
  expect(tries).toBeGreaterThan(2);
  expect(tries).toBeLessThan(12);
});

test("a battery saver's 30 frames a second is not mistaken for a slow device", () => {
  const quality = phone();
  play(quality, 30, () => 1000 / 30);
  expect(quality.scale).toBe(0.85);
});

test("at 30 frames a second, a heavy scene still makes it draw less", () => {
  const quality = phone();
  play(quality, 30, () => 1000 / 30);
  play(quality, 5, (scale) => Math.max(1000 / 30, 90 * scale * scale));
  expect(90 * quality.scale ** 2).toBeLessThan(42);
});

test("when the battery saver ends, 30 frames a second are too few again", () => {
  const quality = phone();
  play(quality, 30, () => 1000 / 30);
  play(quality, 5, () => 16.7);
  play(quality, 5, (scale) => 36 * (scale / 0.85) ** 2);
  expect(quality.scale).toBeLessThan(0.85);
});

test("one long frame is forgiven, and a device that keeps stalling is not", () => {
  const quality = phone();
  play(quality, 5, () => 16.7);
  quality.sample(4000);
  play(quality, 5, () => 16.7);
  expect(quality.scale).toBe(0.85);
  for (let i = 0; i < 4; i++) {
    quality.sample(700);
    play(quality, 0.3, () => 16.7);
  }
  expect(quality.scale).toBeLessThan(0.85);
});

test("a canvas of another size keeps what was learned about the device", () => {
  const quality = phone();
  play(quality, 1.3, () => 25);
  expect(quality.scale).toBe(0.7);
  quality.fit(1170, 1800, 3);
  expect(quality.scale).toBe(0.7);
  quality.fit(2560, 1440, 1);
  expect(quality.scale).toBeLessThan(1.25);
  expect(quality.fineness).toBeLessThan(1);
});

test("the small chambers are the first to go on a slow device", () => {
  const quality = phone();
  expect(quality.fineness).toBe(1);
  play(quality, 5, (scale) => 26 * scale * scale + 6);
  expect(quality.fineness).toBeLessThan(1);
});

test("a picture that stands still is as fine as at first, and pictures that move again are as fast as before", () => {
  const quality = phone();
  const [scale, fineness] = [quality.scale, quality.fineness];
  play(quality, 5, (scale) => 60 * scale * scale);
  const fast = quality.scale;
  expect(quality.settle()).toBe(true);
  expect([quality.scale, quality.fineness]).toEqual([scale, fineness]);
  // It took long, and that does not matter. Nor is there any need for another one.
  quality.sample(2000);
  expect(quality.settle()).toBe(false);
  quality.stir();
  expect(quality.scale).toBe(fast);
});
