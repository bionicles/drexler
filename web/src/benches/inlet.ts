import { make, write } from "../dom";
import type { Facts } from "../engine";
import { moment, rounded } from "../format";
import { bench, slider } from "./bench";
import { rate } from "./valleys";

export function inlet({ lock, drum, warm }: Facts): HTMLElement {
  let grip = drum.binding, delay = 0, temperature = warm[1];
  const result = make("p", { "aria-live": "polite" });
  const renew = () => {
    const lost = -Math.expm1(-rate(grip, lock.room) * lock.cold - rate(grip, temperature) * (lock.warm + delay));
    write(result, `At full traffic, ${rounded(lost * lock.capacity, 4)} molecules per second leave incoming heads in one mill. That uses ${rounded(100 * lost / lock.allowance, 4)}% of its allowance for all stray gas.`);
  };
  const box = bench("Rehearsed", "An energy estimate stands in for the barrier to escape. Test pauses too. A lost molecule can spoil another block.",
    make("p", {}, `${lock.heads} heads ride across each strip, ${rounded(lock.row * 1e9)} nm apart. Strips follow every ${rounded(lock.pitch * 1e9)} nm at ${rounded(lock.speed * 1000)} mm/s. Allow ${moment(lock.cold)} at ${lock.room} K and ${moment(lock.warm)} warm before the first taker.`),
    make("div.mixer.named", {},
      slider("Energy to escape", { least: 1.1, most: 1.6, step: 0.001, value: grip }, v => `${grip = v} eV`, renew),
      slider("Mill temperature", { least: warm[0], most: warm[1], step: 1, value: temperature }, v => `${temperature = v} K`, renew),
      slider("Delay at the mill", { least: 0, most: 1, step: 0.001, value: 0 }, v => `${rounded((delay = v) * 1000)} ms`, renew)),
    result);
  renew();
  return box;
}
