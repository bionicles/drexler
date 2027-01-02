import { make, write } from "../dom";
import type { Facts } from "../engine";
import { percent, rounded } from "../format";
import { bench, slider } from "./bench";
import { inspect } from "./filling";

export function pocket({ lock, drum, vacancy, aim, exhaust }: Facts): HTMLElement {
  let { stick, wrong, blind } = lock;
  let dose = 1;
  const report = make("dl.figures", { "aria-live": "polite" });
  const verdict = make("p", {});
  const renew = () => {
    const result = inspect(lock.hits * dose, stick, vacancy, wrong, blind, lock.heads);
    const bad = result.bad === null ? null : Math.min(1, result.bad + lock.poison * dose);
    const row = (title: string, value: string) => make("div", {}, make("dt", {}, title), make("dd", {}, value));
    report.replaceChildren(
      row("Empty before inspection", result.empty.toExponential(2)),
      row("Wrong or still holding hydrogen", percent(result.damaged)),
      row("Correct ring before inspection", percent(result.good)),
      row("Whole strips admitted", percent(result.pass)),
      row("Bad per billion admitted heads", bad === null ? "None admitted" : rounded(1e9 * bad, 4)),
      row("Largest blocks passing loading alone", bad === null ? "—" : percent(Math.exp(aim.pairs * Math.log1p(-bad)))),
    );
    write(verdict, bad === null ? "No strip gets through." :
      `${bad <= exhaust.missed ? "Within" : "Over"} the allowance of ${rounded(exhaust.missed * 1e9, 3)} per billion. A missed load can cost a block or damage a taker.`);
  };
  const box = bench("Rehearsed", "Independent hits and faults. We count each impurity hit as damage. The test assumes we can spot a wrong bond. We cannot yet put measured odds on any of these products.",
    make("p", {}, `Expose ${lock.heads} heads together at ${lock.dose} Pa for ${drum.dose * 1000} ms. Reject the strip if one head fails.`),
    make("div.mixer.named", {},
      slider("Exposure", { least: 0, most: 3, step: 0.01, value: dose }, v => `${rounded((dose = v) * drum.dose * 1000)} ms`, renew),
      slider("Hits that stick", { least: 0, most: 0.2, step: 0.001, value: stick }, v => percent(stick = v), renew),
      slider("Wrong product per capture", { least: -8, most: -1, step: 0.1, value: Math.log10(wrong) }, v => (wrong = 10 ** v).toExponential(2), renew),
      slider("Faults the check misses", { least: -9, most: 0, step: 0.1, value: Math.log10(blind) }, v => (blind = 10 ** v).toExponential(2), renew)),
    report, verdict);
  renew();
  return box;
}
