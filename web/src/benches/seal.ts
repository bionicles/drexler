import { make, write } from "../dom";
import type { Facts } from "../engine";
import { rounded } from "../format";
import { bench, slider } from "./bench";

export function seal({ lock }: Facts): HTMLElement {
  let changes = lock.changes;
  const left = make("p", { "aria-live": "polite" });
  const renew = () => {
    const gas = lock.gas * Math.exp(lock.changes - changes);
    write(left, `Free gas from both pump steps uses ${rounded(100 * gas / lock.allowance, 4)}% of the allowance at full traffic. Count ${gas.toExponential(2)} molecules per head.`);
  };
  const pick = slider("Volumes pumped per gas", { least: 0, most: 30, step: 1, value: changes }, v => String(changes = v), renew);
  renew();
  return bench("Rehearsed", "The gas mixes evenly. Molecules on surfaces can stay longer. Test the whole strip over bare diamond.",
    make("p", {}, `Heat the used strip to ${lock.hot} K with both doors shut. Pump away hydrogen. Cool before admitting acetylene. Pump again before opening the door.`),
    make("div.mixer.named", {}, pick), left);
}
