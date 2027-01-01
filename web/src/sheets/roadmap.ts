// "What would it take?": what to find out first for a given sum, and what each result would change.

import { BENCHES } from "../benches";
import { offer } from "../benches/bench";
import { make, write } from "../dom";
import { programme, type Experiment, type Facts, type News, type Programme, type Question } from "../engine";
import { dollars, percent, quantity, rounded } from "../format";
import { between } from "../prices";
import type { Sheet } from "./sheet";

/** Budgets on the slider, as powers of ten of dollars. */
const BUDGET = { least: 4, most: 7.4, usual: 6 };

/** Ways an experiment might turn out. */
const NEWS: [News, name: string][] = [
  ["good", "Good news"],
  ["bad", "Bad news"],
  ["nothing", "No answer"],
];

const STAKES: Record<Question["stake"], string> = {
  Everything: "We know of no other way to make the factory work.",
  Redesign: "We would need a different design.",
  Slower: "It would cost speed or money.",
};

export class RoadmapSheet {
  private budget = 10 ** BUDGET.usual;
  /** Results the viewer has made up, in order. */
  private news: [string, News][] = [];
  private readonly figures = make("dl.figures", { "aria-live": "polite" });
  private readonly supposed = make("section", {});
  private readonly steps = make("section", {});
  private readonly amount = make("output", {});
  /** Test benches that have been set up. */
  private readonly benches = new Map<string, HTMLElement>();
  private readonly input = this.slider();

  constructor(
    sheet: Sheet,
    private readonly facts: Facts,
  ) {
    sheet.page.append(
      make(
        "p.lead",
        {},
        "What should we test first? Set a research budget to see which experiments could tell us the most.",
      ),
      make("div.mixer", {}, make("label", {}, this.input, this.amount)),
      this.figures,
      this.supposed,
      this.steps,
      make(
        "footer",
        {},
        make(
          "p",
          {},
          "Prices and chances are our own estimates, not quotes. Experiments are ranked by how much they are expected to tell about the limits of this design for each dollar. Every result changes the ranking.",
        ),
        make(
          "p",
          {},
          make(
            "a",
            { href: "https://github.com/bionicles/drexler/blob/main/docs/ROADMAP.md" },
            "The whole roadmap: sources, earlier programmes, and when to stop",
          ),
        ),
      ),
    );
    this.update();
  }

  private slider(): HTMLInputElement {
    const input = make("input", {
      type: "range",
      id: "budget",
      min: String(BUDGET.least),
      max: String(BUDGET.most),
      step: "0.1",
      value: String(BUDGET.usual),
      "aria-label": "Budget",
    }) as HTMLInputElement;
    input.addEventListener("input", () => {
      this.budget = 10 ** input.valueAsNumber;
      this.update();
    });
    return input;
  }

  private suppose(id: string, news: News | undefined): void {
    this.news = this.news.filter(([other]) => other !== id);
    if (news) this.news.push([id, news]);
    // The button that was pressed goes away, so its place is taken by what it led to. Only the keyboard has to follow.
    const preventScroll = !document.activeElement?.matches(":focus-visible");
    this.update();
    const next = [this.supposed, this.steps].map((list) => list.querySelector<HTMLElement>(`[data-experiment="${id}"] :is(button, summary)`));
    (next.find((element) => element) ?? this.input).focus({ preventScroll });
  }

  private update(): void {
    const plan = programme(this.budget, this.news);
    write(this.amount, dollars(this.budget));
    this.input.setAttribute("aria-valuetext", dollars(this.budget));
    const fact = (name: string, value: string, note: string) =>
      make("div", {}, make("dt", {}, name), make("dd", {}, value, make("small", {}, note)));
    this.figures.replaceChildren(
      fact("Research plan", count(plan.steps.length, "experiment"), `for ${dollars(plan.spent)}, in ${count(Math.round(plan.months), "month")}`),
      fact("Expected reduction in uncertainty", percent(plan.cleared), "about which design limits we can meet. Bigger risks carry more weight."),
      fact("Chance of bad news", chance(plan.bad), "at least one limit looks out of reach"),
      fact("Chance of a dead end", chance(plan.fatal), "bad news with no known alternative"),
    );
    this.supposed.replaceChildren(...this.results(plan));
    const open = new Set([...this.steps.querySelectorAll("details[open]")].map((it) => it.getAttribute("data-experiment")));
    this.steps.replaceChildren(
      make("h3", {}, this.news.length ? "What to do now" : "What to do first"),
      ...(plan.steps.length
        ? plan.steps.map((step) => this.step(step, plan, open.has(step.experiment)))
        : [make("p", {}, "No further tests fit this budget.")]),
      ...this.others(plan, open),
    );
  }

  /** Test benches of experiments that the plan does not buy: trying them costs nothing. */
  private others(plan: Programme, open: Set<string | null>): HTMLElement[] {
    const others = Object.keys(BENCHES).filter((id) => plan.steps.every((step) => step.experiment !== id));
    if (!others.length) return [];
    const entries = others.map((id) => {
      const { name, how } = this.experiment(id);
      const element = make("details", { "data-experiment": id }, make("summary", {}, make("span.title", {}, name)), make("p", {}, how), this.bench(id));
      (element as HTMLDetailsElement).open = open.has(id);
      return element;
    });
    return [make("h3", {}, "Not in this plan, but free to try here"), ...entries];
  }

  /** What the viewer has supposed, and what no longer makes sense because of it. */
  private results(plan: Programme): HTMLElement[] {
    if (!this.news.length) return [];
    const line = ([id, news]: [string, News]) => {
      const undo = make("button.plain", { type: "button" }, "Take back");
      undo.addEventListener("click", () => this.suppose(id, undefined));
      const name = NEWS.find(([other]) => other === news)![1];
      return make("li", { "data-experiment": id }, make("span", {}, this.experiment(id).name, make("small", {}, name)), undo);
    };
    const dropped = plan.dropped.map((id) => this.experiment(id).name);
    return [
      make("h3", {}, "Assumed results"),
      make("ul.supposed", {}, ...this.news.map(line)),
      dropped.length > 0 && make("p.aside", {}, `No longer worth doing: ${dropped.join("; ")}.`),
    ].filter((element) => element !== false);
  }

  private step(step: Programme["steps"][number], plan: Programme, open: boolean): HTMLElement {
    const experiment = this.experiment(step.experiment);
    const asked = this.facts.questions
      .map((question, index) => ({ question, holds: plan.chances[index]! }))
      .filter(({ question }) => experiment.readings.some((reading) => reading.question === question.id));
    const buttons = NEWS.map(([news, name]) => {
      const button = make("button.plain", { type: "button" }, name);
      button.addEventListener("click", () => this.suppose(experiment.id, news));
      return button;
    });
    const [begin, end] = step.when.map(Math.round);
    const schedule = begin === 0 ? `Start now and finish by month ${end}` : `Start in month ${begin} and finish by month ${end}`;
    const element = make(
      "details",
      { "data-experiment": experiment.id },
      make("summary", {}, make("span.title", {}, experiment.name), make("span.mass", {}, dollars(step.price))),
      make("p", {}, experiment.how),
      make("p", {}, make("small", {}, `${between(experiment.cost)}. ${schedule}. Test outcomes · ${chance(step.bad)} bad news, ${chance(experiment.chance - step.bad)} good news, ${chance(1 - experiment.chance)} no answer.`)),
      ...asked.map(({ question, holds }) => belief(question, holds)),
      make("div.what-if", {}, make("small", {}, "Try a possible result"), ...buttons),
    ) as HTMLDetailsElement;
    element.open = open;
    if (experiment.id in BENCHES) element.append(this.bench(experiment.id));
    return element;
  }

  /** A button that sets up the test bench for an experiment, in its place. It stays there when the plan changes. */
  private bench(id: string): HTMLElement {
    const before = this.benches.get(id);
    if (before) return before;
    const box = offer("Try it here", () => BENCHES[id]!(this.facts));
    this.benches.set(id, box);
    return box;
  }

  private experiment(id: string): Experiment {
    return this.facts.experiments.find((experiment) => experiment.id === id)!;
  }
}

/** One question: what is plausible today, and what the design needs. */
function belief(question: Question, holds: number): HTMLElement {
  const { ask, unit, prior, limit, stake, otherwise } = question;
  const needs =
    limit === "Yes" ? "Yes." : "AtMost" in limit ? `At most ${quantity(limit.AtMost, unit, 4)}.` : `At least ${quantity(limit.AtLeast, unit, 4)}.`;
  return make(
    "div.belief",
    {},
    make("p", {}, ask),
    "Yes" in prior ? false : range("Decades" in prior ? prior.Decades : prior.Plain, "Decades" in prior, limit, unit),
    make("small", {}, `Required answer — ${needs} We estimate a ${chance(holds)} chance that the design meets this requirement.`),
    make("small", {}, `If it falls short — ${otherwise} ${STAKES[stake]}`),
  );
}

/** A bar from the lowest to the highest plausible answer: solid where the design can live with it, hollow where not. */
function range(values: [number, number, number], decades: boolean, limit: Question["limit"], unit: string): HTMLElement {
  const place = (value: number) => (decades ? Math.log10(value) : value);
  const [low, mid, high] = values.map(place) as [number, number, number];
  const most = typeof limit === "object" && "AtMost" in limit;
  const edge = place(typeof limit === "object" ? Object.values(limit)[0]! : 0);
  // Room for a limit that lies outside what is plausible.
  const [left, right] = [Math.min(low, edge), Math.max(high, edge)];
  const share = (value: number) => (100 * (value - left)) / (right - left);
  const mark = (name: string, from: number, to = from) => {
    const element = make(`i.${name}`, {});
    element.style.left = `${share(from)}%`;
    if (to !== from) element.style.width = `${share(to) - share(from)}%`;
    return element;
  };
  const inside = Math.min(high, Math.max(low, edge));
  const [good, bad] = most ? [[low, inside], [inside, high]] : [[inside, high], [low, inside]];
  const said = `The outline spans the initial estimate from ${quantity(values[0], unit, 4)} to ${quantity(values[2], unit, 4)}. The dot marks the middle estimate of ${quantity(values[1], unit, 4)}. The line marks the limit. Filled values qualify.`;
  const tick = (point: number) => quantity(decades ? 10 ** point : point, unit, 4);
  return make(
    "figure",
    {},
    make(
      "div.range",
      { role: "img", "aria-label": said },
      bad![0] !== bad![1] && mark("bad", bad![0]!, bad![1]),
      good![0] !== good![1] && mark("good", good![0]!, good![1]),
      mark("middle", mid),
      mark("limit", edge),
    ),
    make("small.ticks", {}, make("span", {}, tick(left)), decades && "Log scale", make("span", {}, tick(right))),
    make("figcaption", {}, make("small", {}, said)),
  );
}

/** A chance, never quite certain. */
function chance(share: number): string {
  if (share === 0 || share === 1) return percent(share);
  if (share > 0.99) return "over 99%";
  return share < 0.01 ? "under 1%" : `${rounded(Math.round(share * 100))}%`;
}

function count(amount: number, unit: string): string {
  return `${amount} ${unit}${amount === 1 ? "" : "s"}`;
}
