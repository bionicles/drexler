// The control room: a twin of the line. What it could do, what holds it back, what is wrong with it, and what to change.

import { make, write } from "../dom";
import { askTwin, type Answer, type Asked, type Facts, type Fault, type Reading, type Station } from "../engine";
import { mass, percent, rounded } from "../format";
import { BARS, EFFORTS, FAULTS, STATIONS, along, every, fullPace, verdict } from "../verdict";
import { DayCurve } from "./day";
import type { Balance } from "./plan";
import type { Sheet } from "./sheet";

interface Trial {
  seconds: number;
  cars: number;
  hours: number | null;
  cold: number;
  repair: [hatch: number, slot: number, kind: string, minutes: number];
}

declare module "../engine" {
  interface Answer {
    feed: Balance;
    dock: [film: Trial, stocked: Trial, daily: Trial];
    mistakes: number;
  }
}

/** Cars a day on the slider, as powers of ten. */
const WANTED = { least: 0, most: 3.5, usual: 0 };
/** Days until all mills are replaced. */
const RENEWED = { least: 1, most: 365, usual: 7 };

/** Hours until something is repaired. */
const REPAIR = { least: 1, most: 16, usual: 6 };

/** What the gauges measure. */
const GAUGES: [name: string, value: (reading: Reading) => string][] = [
  ["Cars a day", (it) => rounded(it.cars, 3)],
  ["New blocks rejected (assumed errors)", (it) => percent(it.scrap)],
  ["Tool steps per second while running", (it) => rounded(it.tools, 3)],
  ["Water outlet temperature", (it) => `${rounded(it.water[0], 3)} °C`],
  ["Mill temperature in a long run", (it) => `${rounded(it.water[1], 3)} °C`],
  ["Gas pressure loss", (it) => percent(it.loss)],
  ["Assembly time per car", (it) => `${rounded(it.arms, 3)} s`],
  ["Stray molecules per mill per second", (it) => rounded(it.stray, 2)],
];

export class TwinSheet {
  private readonly asked: Asked = { changes: [], wanted: 10 ** WANTED.usual, broken: null, seed: 1, old_cars: false, care: { spares: 1, renewed: RENEWED.usual }, repair: REPAIR.usual };
  private readonly amount = make("output", {});
  private readonly result = make("p.lead", { "aria-live": "polite" });
  private readonly stations = make("dl.stations", {});
  private readonly supply = make("p", {});
  private readonly returns = make("p", {});
  private readonly year = make("p", {});
  private readonly way = make("ol.way", {});
  private readonly gauges = make("tbody", {});
  private readonly verdict = make("p.aside", { "aria-live": "polite" });
  private readonly size = make("input", { type: "range", min: "0.05", max: "1", step: "0.05", value: "0.5", "aria-label": "How bad it is", "aria-labelledby": "fault-severity" }) as HTMLInputElement;
  private readonly extent = make("output", {});
  private readonly repair = make("input", { type: "range", min: String(REPAIR.least), max: String(REPAIR.most), step: "1", value: String(REPAIR.usual), "aria-label": "Hours until it is repaired" }) as HTMLInputElement;
  private readonly lasts = make("output", {});
  private readonly day = new DayCurve();
  private readonly full = make("p", {});
  private readonly choices: HTMLInputElement[];
  private readonly days = make("output", {});
  private readonly wear = make("p", { "aria-live": "polite" });
  private readonly shelves = make("p", {});
  /** The way that the button leads. */
  private found: number[] = [];
  private isFresh = true;
  private readonly go = make("button.solid", { type: "button" }, "Apply these changes");

  constructor(
    sheet: Sheet,
    private readonly facts: Facts,
  ) {
    const wanted = make("input", { type: "range", min: String(WANTED.least), max: String(WANTED.most), step: "0.05", value: String(WANTED.usual), "aria-label": "Cars a day" }) as HTMLInputElement;
    wanted.addEventListener("input", () => {
      this.asked.wanted = Number((10 ** wanted.valueAsNumber).toPrecision(2));
      wanted.setAttribute("aria-valuetext", `${rounded(this.asked.wanted)} ${this.asked.wanted === 1 ? "car" : "cars"} a day`);
      this.update();
    });
    this.choices = facts.changes.map((_, index) => {
      const box = make("input", { type: "checkbox" }) as HTMLInputElement;
      box.addEventListener("change", () => this.set(this.choices.flatMap((other, n) => (other.checked ? [n] : []))));
      box.dataset.change = String(index);
      return box;
    });
    const old = make("input", { type: "checkbox" }) as HTMLInputElement;
    old.addEventListener("change", () => {
      this.asked.old_cars = old.checked;
      this.update();
    });
    this.go.addEventListener("click", () => this.set(this.found));
    const undo = make("button.plain", { type: "button" }, "Undo design changes");
    undo.addEventListener("click", () => this.set([]));
    const broken = make(
      "select",
      { "aria-label": "What breaks" },
      make("option", { value: "" }, "Nothing"),
      ...Object.entries(FAULTS).map(([value, name]) => make("option", { value }, name)),
    ) as HTMLSelectElement;
    const damage = () => {
      this.asked.broken = broken.value ? [broken.value as Fault, this.size.valueAsNumber] : null;
      this.asked.seed++;
      this.update();
    };
    broken.addEventListener("change", damage);
    this.size.addEventListener("input", damage);
    this.repair.addEventListener("input", () => {
      this.asked.repair = this.repair.valueAsNumber;
      this.update();
    });

    const renewed = make("input", { type: "range", min: "0", max: "1", step: "0.02", value: String(Math.log(RENEWED.usual) / Math.log(RENEWED.most)), "aria-label": "How often mills are replaced" }) as HTMLInputElement;
    renewed.addEventListener("input", () => {
      this.asked.care.renewed = Math.round(RENEWED.most ** renewed.valueAsNumber);
      renewed.setAttribute("aria-valuetext", every(this.asked.care.renewed));
      this.update();
    });
    const spares = make("input", { type: "checkbox" }) as HTMLInputElement;
    spares.checked = this.asked.care.spares > 0;
    spares.addEventListener("change", () => {
      this.asked.care.spares = Number(spares.checked);
      this.update();
    });

    const heading = (...names: string[]) => make("tr", {}, ...names.map((name) => make("th", { scope: "col" }, name)));
    sheet.page.append(
      make("p", {}, "Test the proposed factory. How many cars should it deliver each day?"),
      make("div.mixer", {}, make("label", {}, wanted, this.amount)),
      this.result,
      make("p.aside", {}, "No calculation has laid a whole row without help yet, so we cannot count on any output from this wall."),
      this.supply,
      make("section", {}, make("h3", {}, "Capacity in cars per day"),
        make("small", {}, "Each tick means ten times the previous rate. The vertical line marks your target."), this.stations, this.year),
      make(
        "section",
        {},
        make("h3", {}, "How to reach the target"),
        make("label.choice", {}, old, make("span", {}, "Allow reuse of blocks from old cars")),
        this.way,
        make("div.links", {}, this.go, undo),
      ),
      make(
        "section",
        {},
        make("h3", {}, "Break something"),
        make("p", {}, "Choose a fault. The model tries to identify it from imperfect gauge readings."),
        make("div.mixer", {}, make("label.breaks", {}, make("span", {}, "What breaks"), broken), make("small", { id: "fault-severity" }, "Fault severity as a share of the worst case"), make("label", {}, this.size, this.extent)),
        make("table.gauges", {}, make("thead", {}, heading("Gauge", "Model", "Simulated reading")), this.gauges),
        this.verdict,
        make("p", {}, "If the fault starts at 8:00, how long will repairs take?"),
        make("div.mixer", {}, make("label", {}, this.repair, this.lasts)),
        this.day.box,
      ),
      make("section", {}, make("h3", {}, "A car every thirty seconds"), this.full),
      make(
        "section",
        {},
        make("h3", {}, "How long it lasts"),
        make("p", {}, `We assume that each hydrogen atom knocked off a mill by radiation disables it. When a shelf loses its supply, every car risks the same missing parts.`),
        make("p", {}, `The mills weigh ${rounded(facts.mills, 2)} kg in total. We still need a way to replace them.`),
        make("small", {}, "Replace all mills"),
        make("div.mixer", {}, make("label", {}, renewed, this.days)),
        make("label.choice", {}, spares, make("span", {}, "A spare mill beside every nine")),
        this.wear,
      ),
      make("section", {}, make("h3", {}, "Which shelves run out first?"), this.shelves, this.returns),
      make(
        "section",
        {},
        make("h3", {}, "Changes to try"),
        ...facts.changes.map(({ what, first }, index) => make("label.choice", {}, this.choices[index]!, make("span", {}, what, make("small", {}, `First: ${first}`)))),
      ),
      make(
        "footer",
        {},
        make(
          "p",
          {},
          "A spare set waits at each press. We use the heat and pressure loss during a long run and count pauses when calculating daily output. We estimate failures, seal leaks, acceptable pressure loss and the effect of heat on mistakes. Wear could be worse than the radiation estimate suggests. The design assumes that the sorter and loading pocket meet their targets. Neither has been demonstrated.",
        ),
      ),
    );
  }

  /** Works everything out when the sheet is first opened. */
  open(): void {
    if (this.isFresh) this.update();
    this.isFresh = false;
  }

  private set(changes: number[]): void {
    this.asked.changes = [...changes].sort((a, b) => a - b);
    this.choices.forEach((box, index) => (box.checked = changes.includes(index)));
    this.update();
  }

  private update(): void {
    const answer = askTwin(this.asked);
    const { wanted, broken } = this.asked;
    write(this.amount, `${rounded(wanted)} a day`);
    write(this.extent, broken ? percent(broken[1]) : "");
    this.size.setAttribute("aria-valuetext", this.extent.textContent!);
    this.size.disabled = this.repair.disabled = !broken;
    write(this.lasts, broken ? `${this.asked.repair} ${this.asked.repair === 1 ? "hour" : "hours"}` : "");
    this.day.show(answer.day, this.asked.repair);
    write(this.full, fullPace(answer.full, answer.rear));
    const slowest = answer.limits.find(([station]) => station === answer.slowest)![1];
    write(
      this.result,
      `With the assumed error rates, the limit is ${rounded(slowest, 3)} cars per day, limited by ${STATIONS[answer.slowest].toLowerCase()}.`,
    );
    const { raw, returned, purge, delivered, hydrogen, solid } = answer.feed;
    write(this.supply, `We assume ${rounded(answer.mistakes * 1e9, 3)} errors from heat per billion pairs at room temperature. At this pace we estimate ${percent(answer.should.scrap)} rejects including dirt, leaks and empty pockets. With bought gas the mills need ${mass(raw)} of acetylene a day before sorting. Counting repeated passes, the sorter sends ${mass(returned)} back between stages. It discards ${mass(purge)} and delivers ${mass(delivered)}. The diamond pieces keep ${mass(solid[1])} of hydrogen and release ${mass(hydrogen)}.`);
    const [low, high] = BARS;
    const scale = make("div", {}, make("dt", {}, "Log scale"), make("dd", {}, make("small.ticks", {},
      ...Array.from({ length: high - low + 1 }, (_, i) => make("span", {}, low + i >= 3 ? `${10 ** (low + i - 3)}k` : rounded(10 ** (low + i)))))));
    this.stations.replaceChildren(scale, ...answer.limits.map(([station, cars]) => this.bar(station, cars, station === answer.slowest)));
    const [average, bad, shelves] = answer.year;
    write(this.year, `Counting stock by mass over a simulated year with breakdowns, the average daily output is ${average.toFixed(2)}. On one day in twenty, output falls to ${bad.toFixed(2)} or less. Stored blocks never fall below the amount for ${rounded(shelves, 3)} cars.`);
    this.found = answer.way.map(([change]) => change);
    this.go.hidden = !this.found.length;
    this.way.replaceChildren(
      ...(answer.way.length
        ? answer.way.map(([change, cars]) => make("li", {}, make("span", {}, this.facts.changes[change]!.what, make("small", {}, EFFORTS[this.facts.changes[change]!.effort])), make("b", {}, rounded(cars, 3))))
        : [make("li", {}, make("span", {}, "The buffered wall meets this target on the assumed error rates."))]),
    );
    const last = answer.way.at(-1)?.[1] ?? Infinity;
    if (last < wanted * 0.9999) this.way.append(make("li", {}, make("span", {}, "Nothing else that we know of helps.")));
    this.gauges.replaceChildren(
      ...GAUGES.map(([name, value]) => make("tr", {}, make("th", { scope: "row" }, name), make("td.amount", {}, value(answer.should)), make("td.amount", {}, value(answer.seen)))),
    );
    this.tell(answer);
    write(this.verdict, verdict(answer.diagnosis, !!broken));
  }

  /** What becomes of the shelves: with mills that break, and with no more blocks than for one car. */
  private tell({ silent: [worst, days], order, dock: [film, stocked, daily] }: Answer): void {
    write(this.days, every(this.asked.care.renewed));
    write(
      this.wear,
      `Just before replacement, ${percent(worst)} of shelves lose their supply. Our limit is 1%. Without replacement we reach it after ${days > 730 ? `${rounded(days / 365)} years` : `${rounded(days, 3)} days`}.`,
    );
    const [hatch, , kind, minutes] = film.repair;
    const run = ({ cars, hours }: Trial) =>
      hours == null ? `${cars} cars without waiting` : `${cars} cars before a wait at ${rounded(hours, 4)} hours`;
    write(this.returns, `We size each shelf for its orders. Each side has a reference wall and an oven. We track each hatch separately. We assume one in fifty returns fails and also remove a ${kind.toLowerCase()} part at hatch ${hatch}. A matching spare fills its place. The local mills need ${rounded(minutes, 3)} minutes to restore it. On the film clock each side takes ${rounded(film.seconds, 4)} seconds per turn and finishes ${run(film)}. With five-minute arm cycles each side takes ${rounded(stocked.seconds, 4)} seconds and finishes ${run(stocked)}. The two sides alternate every ${rounded(film.seconds / 2, 3)} seconds in the film and every ${rounded(stocked.seconds / 2, 3)} seconds under load. Rejects on cold trays peak at ${percent(film.cold)} of one car in the film run. At one turn a day we finish ${daily.cars} turns without a wait.`);
    write(
      this.shelves,
      `Suppose we store enough blocks for one car on equally deep shelves. ${order.first === null ? "No shelf runs out." : `The first missing delivery comes ${rounded(order.first)} seconds into the film’s assembly cycle. By the end, ${percent(order.empty)} have missed a delivery.`} The floor needs more blocks than the hollow cabin. We need different shelf depths or a way to move blocks between shelves.`,
    );
  }

  private bar(station: Station, cars: number, isSlowest: boolean): HTMLElement {
    const track = make("span.level", {}, make("i", {}), make("u", {}));
    track.style.setProperty("--reach", `${(100 * along(cars)).toFixed(1)}%`);
    track.style.setProperty("--wanted", `${(100 * along(this.asked.wanted)).toFixed(1)}%`);
    return make("div", isSlowest ? { "data-slowest": "" } : {}, make("dt", {}, STATIONS[station]), make("dd", {}, track, make("b", {}, rounded(cars, 3))));
  }
}
