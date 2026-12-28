// The control room: a twin of the line. What it could do, what holds it back, what is wrong with it, and what to change.

import { make, write } from "../dom";
import { askTwin, type Asked, type Facts, type Fault, type Reading, type Station } from "../engine";
import { percent, rounded } from "../format";
import { EFFORTS, FAULTS, STATIONS, along, verdict } from "../verdict";
import type { Sheet } from "./sheet";

/** Cars a day on the slider, as powers of ten. */
const WANTED = { least: 0, most: 3.5, usual: 0 };
/** What the gauges measure. */
const GAUGES: [name: string, value: (reading: Reading) => string][] = [
  ["Cars a day", (it) => rounded(it.cars, 3)],
  ["Blocks that fail", (it) => percent(it.scrap)],
  ["Steps of a tool in a second", (it) => rounded(it.tools, 3)],
  ["Water that leaves", (it) => `${rounded(it.water[0], 3)} °C`],
  ["Hottest place in the mills", (it) => `${rounded(it.water[1], 3)} °C`],
  ["Gas pressure lost on the way", (it) => percent(it.loss)],
  ["Time for a car", (it) => `${rounded(it.arms, 3)} s`],
];

export class TwinSheet {
  private readonly asked: Asked = { changes: [], wanted: 10 ** WANTED.usual, broken: null, seed: 1, old_cars: false };
  private readonly amount = make("output", {});
  private readonly result = make("p.lead", { "aria-live": "polite" });
  private readonly stations = make("dl.stations", {});
  private readonly year = make("p", {});
  private readonly way = make("ol.way", {});
  private readonly gauges = make("tbody", {});
  private readonly verdict = make("p.aside", { "aria-live": "polite" });
  private readonly size = make("input", { type: "range", min: "0.05", max: "1", step: "0.05", value: "0.5", "aria-label": "How bad it is" }) as HTMLInputElement;
  private readonly extent = make("output", {});
  private readonly choices: HTMLInputElement[];
  /** The way that the button leads. */
  private found: number[] = [];
  private isFresh = true;
  private readonly go = make("button.solid", { type: "button" }, "Change the line like this");

  constructor(
    sheet: Sheet,
    private readonly facts: Facts,
  ) {
    const wanted = make("input", { type: "range", min: String(WANTED.least), max: String(WANTED.most), step: "0.05", value: String(WANTED.usual), "aria-label": "Cars a day" }) as HTMLInputElement;
    wanted.addEventListener("input", () => {
      this.asked.wanted = Number((10 ** wanted.valueAsNumber).toPrecision(2));
      wanted.setAttribute("aria-valuetext", `${rounded(this.asked.wanted)} cars a day`);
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
    const undo = make("button.plain", { type: "button" }, "Back to the line in the film");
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

    const heading = (...names: string[]) => make("tr", {}, ...names.map((name) => make("th", { scope: "col" }, name)));
    sheet.page.append(
      make("p", {}, "This is a twin of the line in the film. Try things here before anyone changes a real one. How many cars do you want in a day?"),
      make("div.mixer", {}, make("label", {}, wanted, this.amount)),
      this.result,
      make("section", {}, make("h3", {}, "What each station could do"), this.stations, this.year),
      make(
        "section",
        {},
        make("h3", {}, "The way there"),
        make("label.choice", {}, old, make("span", {}, "Old cars may be used as well")),
        this.way,
        make("div.links", {}, this.go, undo),
      ),
      make(
        "section",
        {},
        make("h3", {}, "Break something"),
        make("p", {}, "The twin does not know what you have chosen. It only sees the gauges, and those are never quite exact."),
        make("div.mixer", {}, make("label.breaks", {}, make("span", {}, "What breaks"), broken), make("label", {}, this.size, this.extent)),
        make("table.gauges", {}, make("thead", {}, heading("Gauge", "Should show", "Shows")), this.gauges),
        this.verdict,
      ),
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
          "Heat, water, gas flow and the pace of the tools are calculated. How many blocks fail, how often things break, how much pressure the gas may lose, and how much more often hot tools make mistakes are assumptions, because nobody has run such a line. Mills that wait for spares, and for each other, are simulated. Sorting, single shelves and two faults at once are not in it yet.",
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
    this.size.disabled = !broken;
    const slowest = answer.limits.find(([station]) => station === answer.slowest)![1];
    write(
      this.result,
      slowest >= wanted * 0.9999
        ? `Yes: it could make ${rounded(slowest)}.`
        : `No, only ${rounded(slowest)}. ${STATIONS[answer.slowest]} ${answer.slowest === "Mills" || answer.slowest === "Arms" ? "hold" : "holds"} it back.`,
    );
    this.stations.replaceChildren(...answer.limits.map(([station, cars]) => this.bar(station, cars, station === answer.slowest)));
    const [average, bad, shelves] = answer.year;
    write(this.year, `Day and night for a year, with things breaking now and then, it makes ${rounded(average, 3)} a day on average, and ${rounded(bad, 3)} on a bad day. The shelves never hold blocks for fewer than ${rounded(shelves, 2)}.`);
    this.found = answer.way.map(([change]) => change);
    this.go.hidden = !this.found.length;
    this.way.replaceChildren(
      ...(answer.way.length
        ? answer.way.map(([change, cars]) => make("li", {}, make("span", {}, this.facts.changes[change]!.what, make("small", {}, EFFORTS[this.facts.changes[change]!.effort])), make("b", {}, rounded(cars))))
        : [make("li", {}, make("span", {}, "The line in the film is fast enough as it is."))]),
    );
    const last = answer.way.at(-1)?.[1] ?? Infinity;
    if (last < wanted * 0.9999) this.way.append(make("li", {}, make("span", {}, "Nothing else that we know of helps.")));
    this.gauges.replaceChildren(
      ...GAUGES.map(([name, value]) => make("tr", {}, make("th", { scope: "row" }, name), make("td.amount", {}, value(answer.should)), make("td.amount", {}, value(answer.seen)))),
    );
    write(this.verdict, verdict(answer.diagnosis, !!broken));
  }

  private bar(station: Station, cars: number, isSlowest: boolean): HTMLElement {
    const track = make("span.level", {}, make("i", {}), make("u", {}));
    track.style.setProperty("--reach", `${(100 * along(cars)).toFixed(1)}%`);
    track.style.setProperty("--wanted", `${(100 * along(this.asked.wanted)).toFixed(1)}%`);
    return make("div", isSlowest ? { "data-slowest": "" } : {}, make("dt", {}, STATIONS[station]), make("dd", {}, track, make("b", {}, rounded(cars))));
  }
}
