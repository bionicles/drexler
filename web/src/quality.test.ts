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

function phone(): Quality {
  const quality = new Quality();
  quality.begin(1170, 2532, 3);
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
});

test("after a heavy scene it recovers at a cut, but not to what was too much", () => {
  const quality = phone();
  play(quality, 5, () => 60);
  expect(quality.scale).toBe(0.5);
  play(quality, 60, () => 16.7);
  expect(quality.scale).toBe(0.5);
  for (let i = 0; i < 6; i++) {
    quality.cut();
    play(quality, 12, () => 16.7);
  }
  expect(quality.scale).toBeLessThan(0.85);
  expect(quality.scale).toBeGreaterThan(0.5);
});

test("a battery saver's 30 frames a second is not mistaken for a slow device", () => {
  const quality = phone();
  play(quality, 30, () => 1000 / 30);
  expect(quality.scale).toBe(0.85);
});

test("the small chambers are the first to go on a slow device", () => {
  const quality = phone();
  expect(quality.fineness).toBe(1);
  play(quality, 5, (scale) => 26 * scale * scale + 6);
  expect(quality.fineness).toBeLessThan(1);
});
