// The plan: what one product takes in time, matter and energy, and sliders for what it is made of.

import { make, renew, write } from "../dom";
import { DESIGN, type Design, type Engine, type Energy, type Material, type Plan, type Product } from "../engine";
import { capital, count, duration, length, mass, percent, rounded } from "../format";
import type { Sheet } from "./sheet";

export interface Balance {
  raw: number;
  returned: number;
  purge: number;
  delivered: number;
  solid: [carbon: number, hydrogen: number];
  hydrogen: number;
  recovered: number;
  dioxide: [input: number, output: number];
  water: [input: number, output: number];
  oxygen: [input: number, output: number];
}

declare module "../engine" {
  interface Plan {
    streams: Balance;
    book_ratio: number;
    max_fill: number;
    fresh_cars_per_day: number;
    assembly: string;
  }
}

const JOULES_PER_KWH = 3.6e6;
/** An ordinary strong steel, for comparison: kg/m³, Pa, Pa. */
const STEEL = { density: 7850, modulus: 200e9, strength: 1e9 };

const ELEMENTS: Record<string, string> = {
  H: "Hydrogen",
  C: "Carbon",
};

/** Where the energy goes, with the paint that marks each share. */
const USES: [key: keyof Energy, name: string][] = [
  ["bonding", "Bonding atoms"],
  ["purification", "Sorting molecules"],
  ["motion", "Moving parts"],
];

export class PlanSheet {
  /** What was worked out last, for the design chosen. */
  plan: Plan | undefined;
  private engine: Engine | undefined;
  /** How solid to make each material; NaN means the usual. */
  private readonly fills: Float64Array;
  private product = 0;
  private design: Design = DESIGN.arms;
  /** The product that the sliders are for. */
  private mixed: number | undefined;
  private readonly total = make("small.total", {});
  private readonly results = make("div", {});
  private readonly mixer = make("div.mixer", {});
  private readonly supplies = make("div", {});

  constructor(
    sheet: Sheet,
    private readonly materials: Material[],
    private readonly products: Product[],
  ) {
    this.fills = new Float64Array(materials.length).fill(NaN);
    sheet.page.append(
      this.total,
      this.results,
      make(
        "section",
        {},
        make("h3", {}, "What it is made of"),
        make(
          "p",
          {},
          "Solid blocks form a truss in the frame and crossed strips in the skin. The slider sets how much space the solid takes up. Car hardware has a fixed mass.",
        ),
        this.mixer,
      ),
      this.supplies,
    );
  }

  /** Takes on the engine that does the sums, or does without for a while. */
  use(engine: Engine | undefined): void {
    this.engine = engine;
    this.show();
  }

  /** Shows the plan for a product, with every material as designed. */
  choose(index: number): void {
    this.product = index;
    this.mixed = undefined;
    this.fills.fill(NaN);
    this.show();
  }

  /** Shows the plan for another way of putting things together. */
  build(design: Design): void {
    this.design = design;
    this.show();
  }

  private show(): void {
    const { engine } = this;
    if (!engine) return;
    const product = this.products[this.product]!;
    const [arms, line] = [false, true].map((line) => engine.plan(this.product, this.fills, line)) as [Plan, Plan];
    const plan = (this.plan = this.design === DESIGN.line ? line : arms);
    if (this.mixed !== this.product) this.mixer.replaceChildren(...plan.materials.map(({ material }) => this.slider(material)));
    this.mixed = this.product;
    const changed = plan.materials.some(({ material, fill }) => fill !== this.materials.find((item) => item.id === material)!.fill);
    write(this.total, `${product.name} · ${mass(plan.mass)} · ${changed ? "Custom mix" : "Standard mix"}`);
    renew(this.results, ...headlines(plan, product), comparison(product, arms, line));
    renew(this.supplies, ...energy(plan), ...feedstock(plan), ...recycling(plan));
    for (const line of plan.materials) {
      const row = this.mixer.querySelector(`[data-material="${line.material}"]`)!;
      const solid = `${percent(line.fill)} solid`;
      write(row.querySelector(".mass")!, mass(line.mass));
      write(row.querySelector("output")!, solid);
      row.querySelector("input")!.setAttribute("aria-valuetext", solid);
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
      max: String(Math.floor(100 * this.plan!.max_fill) / 100),
      step: "0.01",
      value: String(material.fill),
      "aria-label": `Solid fraction of the ${material.name.toLowerCase()}`,
    }) as HTMLInputElement;
    input.addEventListener("input", () => {
      this.fills[index] = input.valueAsNumber;
      this.show();
    });
    const property = (name: string, steel: string) =>
      make("div", {}, make("dt", {}, name), make("dd", {}, make("span.value", {}), make("small", {}, `Steel · ${steel}`)));
    return make(
      "details",
      { name: "material", "data-material": id },
      make("summary", {}, make("span.title", {}, material.name), make("span.mass", {})),
      make("p", {}, material.id === "Frame" ? "An open lattice supports the load." : `${capital(material.role)}.`),
      make("label", {}, input, make("output", {})),
      make(
        "dl.properties",
        {},
        property("Density", `${rounded(STEEL.density, 3)} kg/m³`),
        property("Stiffness", `${rounded(STEEL.modulus / 1e9)} GPa`),
        property("Strength", `${rounded(STEEL.strength / 1e6)} MPa`),
      ),
    );
  }
}

function headlines(plan: Plan, product: Product): HTMLElement[] {
  const fact = (name: string, value: string, note: string) =>
    make("div", {}, make("dt", {}, name), make("dd", {}, value, make("small", {}, note)));
  return [
    make("h3.product", {}, `${product.name}, ${length(product.length)} long`),
    make("p", {}, plan.assembly),
    make("p", {}, "In the car view the frame is drawn coarser than it is. Each strut is 5 mm long and 0.43 mm thick."),
    make(
      "dl.figures",
      {},
      fact("First delivery", duration(plan.latency), "with all blocks in stock"),
      fact("Weight", mass(plan.mass), "from the bill of materials"),
      fact("Blocks", count(plan.blocks), "equivalent solid blocks"),
      fact("Atoms", count(plan.atoms), "worked out from the weight"),
    ),
    make(
      "p.aside",
      {},
      `The wider reference wall supplies ${rounded(plan.fresh_cars_per_day, 4)} new cars a day in the model. The film allows ${duration(plan.latency)} for the first delivery. The next product can start before the first one leaves. Making the blocks takes much longer. At the book’s ten million steps a second, a single tool would need ${count(plan.one_tip_years)} years.`,
    ),
  ];
}

/** Arms, as in the book, next to a line, which is our own idea. */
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
      `The book proposes robotic arms. We chose four arms to place 27 parts in sequence. Our alternative uses nine hatches to feed rows of parts to moving presses. In the film, this line could assemble a ${product.name.toLowerCase()} ${rounded(takt(arms) / takt(line))} times as often.`,
    ),
    make(
      "table.versus",
      {},
      make("tr", {}, make("td", {}), make("th", { scope: "col" }, "Arms"), make("th", { scope: "col" }, "Line")),
      row("Between deliveries", (plan) => duration(takt(plan))),
      row("First delivery", (plan) => duration(plan.latency)),
      row("Heat if mills kept up", (plan) => `${rounded(plan.mill_power / 1e9, 3)} GW`),
    ),
    make(
      "p.aside",
      {},
      "These times assume the parts are ready. The film moves the arms faster than our grip calculation allows. The line needs presses that work from the sides, and one bad joint stops it. See the control room for rates that include restocking.",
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
      make("li", {}, make(`i.${key}`, {}), name, make("b", {}, `${rounded(kwh, 3)} kWh/kg`)),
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
        `${rounded(plan.energy_total / JOULES_PER_KWH, 3)} kilowatt-hours in all, or ${rounded(total / JOULES_PER_KWH, 3)} kWh per kilogram. The bar and list show energy per kilogram in the same order. The smallest share may be too narrow to see.`,
      ),
      bar,
      list,
      make("p", {}, `Per kilogram of carbon, electricity for bonding, sorting and hydrogen removal is ${rounded(plan.book_ratio)} times the book’s coal comparison. The heat row also counts the reaction. Making other materials remains unpriced.`),
    ),
  ];
}

function feedstock(plan: Plan): HTMLElement[] {
  const { raw, returned, delivered, hydrogen, purge } = plan.streams;
  return [
    make(
      "section",
      {},
      make("h3", {}, "Raw material"),
      make("p", {}, `Before mill rejects, buy ${mass(raw)} of acetylene. The sorter passes ${mass(returned)} back between stages, counting each pass. It discards ${mass(purge)} and delivers ${mass(delivered)}. ${hydrogen < 0 ? "Supply" : "Collect"} ${mass(Math.abs(hydrogen))} of hydrogen. The table counts atoms retained in the product.`),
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

function recycling({ recycling, mass: kg }: Plan): HTMLElement[] {
  const { gases } = recycling as Plan["recycling"] & { gases: Balance };
  const amount = (perKg: number) => mass(kg * perKg);
  return [
    make(
      "section",
      {},
      make("h3", {}, "When you are done with it"),
      make(
        "p",
        {},
        `We assume the factory can reuse ${percent(recycling.blocks)} of the mass in whole bodies and parts. Of ${amount(gases.solid[0])} of carbon burned, ${amount(gases.recovered)} returns after sorting. The oven uses ${amount(gases.oxygen[0])} of oxygen and gives off ${amount(gases.water[1])} of water. To replace the rejects, add ${amount(gases.dioxide[0])} of carbon dioxide. Synthesis uses ${amount(gases.water[0])} of water and releases ${amount(gases.oxygen[1])} of oxygen. The next build would use ${percent(recycling.energy / recycling.virgin_energy)} of the energy needed to start from scratch. This excludes standby heating and the cost of making other materials.`,
      ),
    ),
  ];
}
