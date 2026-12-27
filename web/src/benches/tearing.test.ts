import { expect, test } from "bun:test";
import data from "../../assets/bench/joints.json";
import { bears, type Tearing } from "./tearing";

const tearing = data as unknown as Tearing;
const faces = { energy: 6, strength: 8.5e9 };
const modulus = 6e9;

test("the larger a joint, the less it bears for its size", () => {
  for (const load of ["pull", "lift"] as const) {
    let before = Infinity;
    for (let log = -7.5; log <= 0; log += 0.1) {
      const now = bears(tearing, load, faces, modulus, 10 ** log);
      expect(now).toBeGreaterThan(0);
      expect(now).toBeLessThanOrEqual(1.001 * before);
      before = now;
    }
  }
});

test("a joint a hundred times longer bears a tenth, once it opens as a crack", () => {
  const at = (metres: number) => bears(tearing, "pull", faces, modulus, metres);
  expect(at(1e-3) / at(1e-1)).toBeCloseTo(10, 5);
});

test("sizes between two that were calculated lie between them", () => {
  const unit = (modulus * faces.energy) / faces.strength ** 2;
  tearing.ratios.forEach((ratio, index) => {
    expect(bears(tearing, "lift", faces, modulus, ratio * unit) / faces.strength).toBeCloseTo(tearing.loads.lift.peaks[index]!, 2);
  });
});
