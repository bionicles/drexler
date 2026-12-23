// The plan: what one product takes in time, matter and energy, and sliders for what it is made of.

import { make, write } from "../dom";
import { DESIGN, type Design, type Engine, type Energy, type Material, type Plan, type Product } from "../engine";
import { capital, count, duration, length, mass, percent, rounded } from "../format";
import type { Sheet } from "./sheet";

const JOULES_PER_KWH = 3.6e6;
/** An ordinary strong steel, for comparison: kg/m³, Pa, Pa. */
const STEEL = { density: 7850, modulus: 200e9, strength: 1e9 };

const ELEMENTS: Record<string, string> = {
  H: "Hydrogen",
  C: "Carbon",
  N: "Nitrogen",
  O: "Oxygen",
  Al: "Aluminium",
  Si: "Silicon",
};

/** Where the energy goes, with the paint that marks each share. */
const USES: [key: keyof Energy, name: string][] = [
  ["bonding", "Bonding atoms"],
  ["purification", "Sorting molecules"],
  ["motion", "Moving parts"],
];

export class PlanSheet {
  /** How solid to make each material; NaN means the usual. */
  private readonly fills: Float64Array;
  private product = 0;
  private design: Design = DESIGN.arms;
  private readonly results = make("div", {});
  private readonly mixer = make("div.mixer", {});
  private readonly supplies = make("div", {});

  constructor(
    sheet: Sheet,
    private readonly engine: () => Engine,
    private readonly materials: Material[],
  ) {
    this.fills = new Float64Array(materials.length).fill(NaN);
    sheet.page.append(
      this.results,
      make(
        "section",
        {},
        make("h3", {}, "What it is made of"),
        make(
          "p",
          {},
          "A block is mostly empty space, braced by a fine lattice. How much of it is solid is the one number to choose. More makes it heavier, stiffer and stronger.",
        ),
        this.mixer,
      ),
      this.supplies,
    );
  }

  /** Shows the plan for a product, with every material as designed. */
  choose(index: number): Plan {
    this.product = index;
    this.fills.fill(NaN);
    const plan = this.plan(this.design === DESIGN.line);
    this.mixer.replaceChildren(...plan.materials.map((line) => this.slider(line.material)));
    this.show(plan);
    return plan;
  }

  /** Shows the plan for another way of putting things together. */
  build(design: Design): void {
    this.design = design;
    this.update();
  }

  private plan(line: boolean): Plan {
    return this.engine().plan(this.product, this.fills, line);
  }

  private update(): void {
    this.show(this.plan(this.design === DESIGN.line));
  }

  private show(plan: Plan): void {
    const product = this.engine().products[this.product]!;
    this.results.replaceChildren(...headlines(plan, product), comparison(product, this.plan(false), this.plan(true)));
    this.supplies.replaceChildren(...energy(plan), ...feedstock(plan), ...recycling(plan));
    for (const line of plan.materials) {
      const row = this.mixer.querySelector(`[data-material="${line.material}"]`)!;
      write(row.querySelector(".mass")!, mass(line.mass));
      write(row.querySelector("output")!, `${percent(line.fill)} solid`);
      const properties = row.querySelectorAll(".value");
      write(properties[0]!, `${rounded(line.density)} kg/m³`);
      write(properties[1]!, `${rounded(line.modulus / 1e9)} GPa`);
      write(properties[2]!, `${rounded(line.strength / 1e6)} MPa`);
    }
  }

  private slider(id: string): HTMLElement {
    const index = this.materials.findIndex((material) => material.id === id);
    const material = this.materials[index]!;
    const input = make("input", {
      type: "range",
      min: "0.01",
      max: "1",
      step: "0.01",
      value: String(material.fill),
      "aria-label": `How solid: ${material.name}`,
    }) as HTMLInputElement;
    input.addEventListener("input", () => {
      this.fills[index] = input.valueAsNumber;
      this.update();
    });
    const property = (name: string, steel: string) =>
      make("div", {}, make("dt", {}, name), make("dd", {}, make("span.value", {}), make("small", {}, `steel ${steel}`)));
    return make(
      "details",
      { name: "material", "data-material": id },
      make("summary", {}, make("span.title", {}, material.name), make("span.mass", {})),
      make("p", {}, `${capital(material.role)}.`),
      make("label", {}, input, make("output", {})),
      make(
        "dl.properties",
        {},
        property("Density", rounded(STEEL.density, 3)),
        property("Stiffness", rounded(STEEL.modulus / 1e9)),
        property("Strength", rounded(STEEL.strength / 1e6)),
      ),
    );
  }
}

function headlines(plan: Plan, product: Product): HTMLElement[] {
  const fact = (name: string, value: string, note: string) =>
    make("div", {}, make("dt", {}, name), make("dd", {}, value, make("small", {}, note)));
  return [
    make("h3.product", {}, `${product.name}, ${length(product.length)} long`),
    make(
      "dl.figures",
      {},
      fact("Time", duration(plan.latency), "from button to finished"),
      fact("Weight", mass(plan.mass), "all blocks together"),
      fact("Blocks", count(plan.blocks), "each about half a micron across"),
      fact("Atoms", count(plan.atoms), "every one in its place"),
    ),
    make(
      "p.aside",
      {},
      `One tool tip, placing ten million pieces a second on its own, would need ${count(plan.one_tip_years)} years. Working side by side is what makes it ${duration(plan.latency)}.`,
    ),
  ];
}

/** The book's way of putting parts together next to ours. */
function comparison(product: Product, arms: Plan, line: Plan): HTMLElement {
  const row = (name: string, value: (plan: Plan) => string) =>
    make("tr", {}, make("th", { scope: "row" }, name), make("td.amount", {}, value(arms)), make("td.amount", {}, value(line)));
  const takt = (plan: Plan) => plan.stages[0]!.period;
  return make(
    "section",
    {},
    make("h3", {}, "Two ways to put it together"),
    make(
      "p",
      {},
      `In the book, four arms place 27 parts one after another. On a line, our own design, nine hatches push parts out in rows, and presses close all of them up on the move. Parts travel just as fast, but none has to wait its turn, so a ${product.name.toLowerCase()} comes out ${rounded(takt(arms) / takt(line))} times as often.`,
    ),
    make(
      "table.versus",
      {},
      make("tr", {}, make("td", {}), make("th", { scope: "col" }, "Arms"), make("th", { scope: "col" }, "Line")),
      row("One finished every", (plan) => duration(takt(plan))),
      row("From button to first", (plan) => duration(plan.latency)),
      row("Heat at the mills, to keep up", (plan) => `${count(plan.mill_power)} W`),
    ),
    make(
      "p.aside",
      {},
      "The price: heat comes out that much faster too, one bad joint stops the whole line, and it can only make what closes up from the sides. Nobody has built either.",
    ),
  );
}

function energy(plan: Plan): HTMLElement[] {
  const total = USES.reduce((sum, [key]) => sum + plan.energy[key], 0);
  const bar = make("div.shares", { "aria-hidden": "true" });
  const list = make("ul.uses", {});
  for (const [key, name] of USES) {
    const share = plan.energy[key] / total;
    const part = make(`i.${key}`, {});
    part.style.flexGrow = String(share);
    bar.append(part);
    const kwh = plan.energy[key] / JOULES_PER_KWH;
    list.append(
      make("li", {}, make(`i.${key}`, {}), name, make("b", {}, kwh < 0.005 ? "almost nothing" : `${rounded(kwh)} kWh`)),
    );
  }
  return [
    make(
      "section",
      {},
      make("h3", {}, "Energy"),
      make(
        "p",
        {},
        `${rounded(plan.energy_total / JOULES_PER_KWH, 3)} kilowatt-hours in all. For each kilogram, ${rounded(total / JOULES_PER_KWH)} kWh:`,
      ),
      bar,
      list,
      make("p", {}, "Bonding is the book’s figure. The reactions published so far would take about three times as much."),
    ),
  ];
}

function feedstock(plan: Plan): HTMLElement[] {
  return [
    make(
      "section",
      {},
      make("h3", {}, "Raw material"),
      make(
        "table",
        {},
        ...plan.feedstock.map(({ element, mass: kilograms, source }) =>
          make(
            "tr",
            {},
            make("th", { scope: "row" }, ELEMENTS[element] ?? element),
            make("td", {}, `from ${source}`),
            make("td.amount", {}, mass(kilograms)),
          ),
        ),
      ),
    ),
  ];
}

function recycling({ recycling }: Plan): HTMLElement[] {
  return [
    make(
      "section",
      {},
      make("h3", {}, "When you are done with it"),
      make(
        "p",
        {},
        `Run backwards, ${percent(recycling.blocks)} of the blocks go back on the shelf. The other ${percent(recycling.molecules)} are broken down into molecules and made again. The next one then costs ${percent(recycling.energy / recycling.virgin_energy)} of the energy. How many blocks can be reused is our assumption.`,
      ),
    ),
  ];
}
