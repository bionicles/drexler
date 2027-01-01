import { expect, test } from "bun:test";
import { bearsFlaw, charged, field, latched, pull, stays } from "./pulling";

const POST = { volts: 15, gap: 10e-9, pitch: 100e-9, touches: 5e-4 };

/** Stiffness of blocks, Pa, and a joint with bolts all over: as in crates/apm-core/src/strategy/grip.rs, whose table these sums have to meet. */
const [MODULUS, BOLTS, NEEDED] = [5.83e9, { strength: 8.5e9, energy: 6.02 }, 1.77e6];

test("with a flaw of a millimetre at its edge, only a hand with bolts bears what arms need", () => {
  expect(field(POST)).toBeCloseTo(3e8, -3);
  expect(pull({ ...POST, volts: 30 }) / pull(POST)).toBeCloseTo(4, 12);
  const bears = (hand: Parameters<typeof bearsFlaw>[0], flaw = 1e-3) => bearsFlaw(hand, MODULUS, flaw) / NEEDED;
  expect(bears(charged(POST))).toBeCloseTo(0.05, 2);
  expect(bears(latched(BOLTS, true, 0))).toBeCloseTo(1.7, 1);
  expect(bears(latched(BOLTS, false, 0))).toBeCloseTo(0.029, 2);
  // Two of three may break before it is too weak.
  expect(bears(latched(BOLTS, true, 0.6))).toBeGreaterThan(1);
  expect(bears(latched(BOLTS, true, 0.8))).toBeLessThan(1);
});

test("the table is met, and between and beyond its entries the pull falls steadily", () => {
  const at = (gap: number) => pull({ ...POST, gap: gap * POST.pitch }) / (8.854e-12 * (POST.volts / POST.pitch) ** 2);
  expect(at(0.05)).toBeCloseTo(6.34, 6);
  expect(at(0.2)).toBeCloseTo(0.902, 6);
  expect(at(1)).toBeCloseTo(0.0038, 6);
  const gaps = Array.from({ length: 60 }, (_, n) => 0.03 + 0.017 * n);
  expect(gaps.every((gap, n) => !n || at(gap) < at(gaps[n - 1]!))).toBe(true);
});

test("without charges, posts that touch hold more than the attraction across the gap", () => {
  expect(stays({ ...POST, touches: 0 }).strength).toBeCloseTo(1.59e4, -3);
  expect(stays(POST).strength).toBeGreaterThan(1e5);
  expect(stays({ ...POST, gap: 3e-9 }).strength).toBeGreaterThan(5e5);
});
