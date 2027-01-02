// Which individual climbs might fit the clock?
import { make, write } from "../dom";
import type { Facts } from "../engine";
import { count, percent, rounded } from "../format";
import { choice, slider } from "./bench";
import { hills, needed, requiredPush } from "./closing";
import type { Step } from "./round";
import { assess, BIAS, SPREAD, states } from "./states";
import { ZERO_C } from "./valleys";

function time(seconds: number | null): string {
  if (seconds === null) return "Unknown";
  if (!Number.isFinite(seconds)) return "Never";
  if (seconds < 1e-3) return `${rounded(seconds * 1e6, 3)} µs`;
  if (seconds < 1) return `${rounded(seconds * 1e3, 3)} ms`;
  if (seconds < 3600) return `${rounded(seconds, 3)} s`;
  if (seconds < 86400) return `${rounded(seconds / 3600, 3)} h`;
  if (seconds < 365.25 * 86400) return `${rounded(seconds / 86400, 3)} d`;
  return `${rounded(seconds / (365.25 * 86400), 3)} yr`;
}

function table(body: HTMLElement, ...titles: string[]) {
  return make("table.bench-results", {}, make("thead", {}, make("tr", {}, ...titles.map((title) => make("th", { scope: "col" }, title)))), body);
}

export function machine(facts: Facts, steps: Step[]): HTMLElement[] {
  const { exhaust, drum, warm: [cold, hot] } = facts;
  const cuts = steps.find((s) => s.closing)!.closing!;
  const highest = Math.max(...cuts.flatMap((cut) => {
    const { first, second } = hills(cut, 0);
    return [first, second ?? 0];
  }));
  const bar = (rise: number) => make("i", { style: `width:${100 * rise / highest}%` });
  const proposal = make("small", {});
  const results = make("tbody", {});
  const times = make("tbody", {});
  const clock = make("small", {});
  const whole = make("dd", {});
  const score = make("dd", {});
  const deadline = make("b", {});
  let [force, speed, kelvin, caps] = [0, drum.daily, hot, 1];
  let off = SPREAD;
  let keeps = drum.binding;
  const scale = () => drum.daily / speed;
  const close = () => {
    // No handle remains after withdrawal. A proposed push must work within contact.
    const available = scale() * (force ? facts.stays : drum.pitch);
    write(deadline, force ? `At most ${time(available)} under the tool` : `${time(available)} until the next drum`);
    times.replaceChildren(...cuts.flatMap((cut) => {
      const hill = hills(cut, force);
      const show = (temperature: number) => {
        const seconds = needed(hill, temperature, exhaust.missed);
        const late = seconds !== null && seconds > available;
        return make("td", { class: late ? "late" : "" }, (late ? "× " : "") + time(seconds));
      };
      const bars = make("span.climbs", { "aria-hidden": "true" }, bar(hill.first), hill.second !== undefined && bar(hill.second));
      return [
        make("tr", {}, make("th", { colspan: "3" }, bars, cut.label)),
        make("tr", {}, make("td", {}, `${hill.first.toFixed(3)} / ${hill.second?.toFixed(3) ?? "?"}`), show(hot), show(cold)),
      ];
    }));
  };
  const renew = () => {
    const stays = scale() * facts.stays;
    const waits = scale() * drum.waits;
    const forceNeeded = requiredPush(cuts, cold, exhaust.missed, stays);
    const { peaks, short } = steps.find(step => step.peaks) ?? {};
    const reset = steps.find(step => step.reset)?.reset;
    write(proposal, `On the small pieces we subtract the push times the distance moved. Finishing both gaps at ${cold - ZERO_C} °C in ${time(stays)} would take about ${rounded(forceNeeded, 3)} nN. In a separate slab trial, the gap closed during placement and release.` +
      (peaks ? ` The gap took ${rounded(peaks[2]!, 3)} nN. The first two presses reached ${rounded(Math.max(...peaks), 3)} nN against a limit of ${drum.force} nN.` : "") +
      (short ? ` Stopping 0.10 Å sooner gave ${rounded(short[0]!, 3)} nN on the first. On the second, one lower bond stayed open at the first lift at both shorter stops.` : "") +
      (reset ? ` Pulling a taker free averaged ${rounded(reset, 3)} nN over one interval.` : ""));
    const rows = states(steps, { stays, drum: { ...drum, waits }, exhaust, room: facts.lock.room }, keeps, caps);
    const { round, subset, tests } = assess(rows, kelvin, exhaust.missed, off);
    write(whole, round === null ? "Not known" : percent(round));
    write(score, subset === null ? "Not known" : subset > 0 && subset < 0.0001 ? "<0.01%" : percent(subset));
    write(clock, `Allow ${time(stays)} per visit. Test closure over ${time(drum.dose)} in the lock. The hold test here covers the ${time(waits)} from seating to the first taker. The strip bench covers the whole journey.`);
    results.replaceChildren(...tests.map(({ name, state, share, limit }) => {
      const visits = "keeps" in state ? 1 : state.visits;
      return make("tr", {}, make("th", { scope: "row" }, name), make("td", {}, String(visits)),
        make("td", {}, `${"keeps" in state ? "≥" : "≤"}${limit.toFixed(3)}`),
        make("td", {}, share > 0.995 ? ">99%" : share < 0.005 ? "<1%" : percent(share)));
    }));
  };
  const controls = make("div.mixer.named", {},
    slider("Mill temperature", { least: cold, most: hot, step: 1, value: hot }, (v) => `${Math.round((kelvin = v) - ZERO_C)} °C`, renew),
    slider("Assumed spread in energies", { least: 0, most: 0.3, step: 0.01, value: off }, (v) => `${rounded(off = v)} eV`, renew),
    slider("Assumed energy to escape the tool", { least: 0.8, most: 2, step: 0.001, value: keeps }, (v) => `${rounded(keeps = v, 4)} eV`, renew),
  );
  close();
  renew();
  return [
    choice("Assumed speed for one car a day", [`Daily · ${rounded(drum.daily, 4)} Hz`, `No losses · ${rounded(drum.nominal, 4)} Hz`], (i) => {
      speed = i ? drum.nominal : drum.daily;
      close();
      renew();
    }),
    make("p", {}, make("b", {}, "Can heat close the last two bonds in time?")),
    make("small", {}, `Each bond has a climb in front of it, and can open again. Of ${count(1 / exhaust.missed)} pairs, at most one may be late.`),
    make("div.mixer.named", {}, slider("Assumed push through the handle", { least: 0, most: drum.force, step: 0.05, value: 0 },
      (v) => `${rounded(force = v)} nN`, close)),
    make("p", {}, deadline),
    table(times, "Two climbs (eV)", `${hot - ZERO_C} °C`, `${cold - ZERO_C} °C`),
    make("small", {}, "The bars show both climbs, all on one scale. The times are for both bonds, and × means too slow. The small piece has 54 atoms. From the deeper one, we cut 10 and 8 columns. These pieces have free edges, where the neighbours lean over too far. The slabs repeat without an edge, as stiff as a real block. There we checked the highest points that a faster method found. The climb may be higher between them. All climbs are by the method r²SCAN. The finer one is ωB97M-V, and covers the first bond only so far."),
    proposal,
    make("p", {}, make("b", {}, "Which estimates fit?")),
    controls,
    choice("Assumed visits to give hydrogen to diamond", ["Once", "Twice"], (i) => { caps = i + 1; renew(); }),
    make("dl.figures", { "aria-live": "polite" },
      make("div", {}, make("dt", {}, "Whole round"), whole),
      make("div", {}, make("dt", {}, "Listed tests only"), score)),
    make("small", {}, "The score estimates how likely these energies are to fit the clock. Capture, inspection, hydrogen transfer to and from the head, landing, lower bonds and reset are outside it."),
    table(results, "Test", "Visits", "Limit (eV)", "Chance"),
    clock,
    make("small", {}, `Limits assume no return or wrong turn. Scores count both. We assume independent errors and add ${rounded(BIAS.r2scan)} or ${rounded(BIAS.pbe0)} eV based on other reactions. The hold also borrows a correction from another calculation.`),
  ];
}
