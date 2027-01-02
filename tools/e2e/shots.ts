// Photographs the page in every state worth looking at.

import type { Browser } from "./chrome";
import { SCREENS, Visit, type ScreenName } from "./visit";

/** Puts the page into a state. */
type Scene = (visit: Visit) => Promise<void>;

/** Keys leave a focus ring behind, which most people never see. */
const BLUR = `document.activeElement.blur()`;

const tour =
  (t: number): Scene =>
  async (visit) => {
    await visit.goTo(t);
    await visit.tab.run(BLUR);
  };
const workshop =
  (...steps: string[]): Scene =>
  async (visit) => {
    await visit.goTo(0);
    await visit.click("#to-workshop");
    for (const step of steps) await visit.tab.run(step);
    await Bun.sleep(3500);
  };
/** The molecule zoo, scrolled to one of its clips. */
const zoo =
  (animal: number): Scene =>
  async (visit) => {
    await visit.click("#intro [data-zoo]");
    await visit.tab.until(`document.querySelectorAll("#zoo canvas").length > 0`);
    if (animal > 1) await visit.tab.run(`document.querySelector("#zoo .animal:nth-child(${animal})").scrollIntoView()`);
    await Bun.sleep(4000);
  };
/** A test bench of the plan, after some of its choices. */
const bench = (id: string, ...steps: string[]): Scene => benchFrom("start", id, ...steps);
const benchFrom = (end: "start" | "end", id: string, ...steps: string[]): Scene =>
  async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.click("#truth [data-roadmap]");
    const experiment = `document.querySelector('#roadmap [data-experiment="${id}"]')`;
    await visit.tab.run(`{ const it = ${experiment}; it.open = true; (it.querySelector(".trial") ?? it.querySelector("button:only-child")).scrollIntoView(); it.querySelector("button:only-child")?.click(); }`);
    await visit.tab.until(`!!${experiment}.querySelector(".trial canvas")`);
    // Benches that other scenes have opened are still there.
    for (const step of steps) await visit.tab.run(step.replaceAll(`(".trial`, `("#roadmap [data-experiment=${id}] .trial`));
    await visit.tab.run(`${experiment}.querySelector(".trial").scrollIntoView({ block: "${end}" })`);
    await Bun.sleep(2500);
  };
/** What an entry of the list of gaps shows if one asks it to. */
const sight = (title: string): Scene =>
  async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.tab.run(`{ const it = [...document.querySelectorAll("#truth details")].find((it) => it.textContent.includes("${title}")); it.open = true; it.querySelector("button")?.click(); }`);
    await visit.tab.until(`!!document.querySelector("#truth .trial canvas")`);
    await visit.tab.run(`document.querySelector("#truth .trial").scrollIntoView()`);
    await Bun.sleep(2600);
  };
const slide = (selector: string, value: number) =>
  `{ const slider = document.querySelector(${JSON.stringify(selector)}); slider.value = ${value}; slider.dispatchEvent(new Event("input", { bubbles: true })); }`;

const product = (index: number) => `document.querySelectorAll("#products input")[${index}].click()`;
const design = (index: number) => `document.querySelectorAll("#design input")[${index}].click()`;
const style = (index: number) =>
  `{ const styles = document.querySelector("#style"); styles.selectedIndex = ${index}; styles.dispatchEvent(new Event("change")); }`;

export const SCENES: Record<string, Scene> = {
  intro: () => Bun.sleep(1300),
  // One for each kind of scene in the tour.
  ...Object.fromEntries(
    [10, 45, 62, 90, 130, 161, 178, 206, 212, 232, 247, 290, 306, 320, 335, 353, 375, 400, 425, 470].map((t) => [`t${t}`, tour(t)]),
  ),
  ending: async (visit) => {
    await visit.goTo(0);
    await visit.key("End");
    await visit.tab.run(BLUR);
    await visit.settle();
  },
  workshop: workshop(),
  line: workshop(design(1)),
  compare: workshop(design(2)),
  deepline: workshop(design(1), slide("#zoom", 3)),
  deep: workshop(design(0), slide("#zoom", 5)),
  recycle: workshop(`document.querySelectorAll("#direction input")[1].click()`),
  drone: workshop(product(3)),
  cabin: workshop(product(4)),
  rocket: workshop(product(5)),
  leapt: async (visit) => {
    await workshop(`document.querySelector("#map").hidden = false`)(visit);
    await visit.tab.run(`document.querySelector("#boxes button:nth-child(4)").click()`);
    await Bun.sleep(3500);
  },
  contents: async (visit) => {
    await visit.goTo(90);
    await visit.click("#open-map");
    await Bun.sleep(900);
  },
  factory: workshop(product(6)),
  // From the first part to the finished one.
  ...Object.fromEntries(
    ["humanoid", "chip"].flatMap((name, n) =>
      [0, 9, 17, 25].map((seconds): [string, Scene] => [
        `${name}${seconds || ""}`,
        async (visit) => {
          await workshop(product(1 + n))(visit);
          await Bun.sleep(1000 * seconds);
        },
      ]),
    ),
  ),
  studio: workshop(style(1)),
  electron: workshop(style(2)),
  blueprint: workshop(style(3)),
  // The next one also puts the first product and style back.
  plan: workshop(
    product(0),
    style(0),
    `document.querySelector("#open-plan").click()`),
  mixer: workshop(
    `document.querySelector("#open-plan").click()`,
    `document.querySelector(".mixer details").open = true`,
    slide(".mixer details input", 0.12),
    `document.querySelector(".mixer").scrollIntoView()`,
  ),
  energy: workshop(
    `document.querySelector("#open-plan").click()`,
    `document.querySelector("#plan .shares").closest("section").scrollIntoView()`,
  ),
  control: workshop(`document.querySelector("#workshop [data-twin]").click()`),
  broken: workshop(
    `document.querySelector("#workshop [data-twin]").click()`,
    slide('#twin input[aria-label="Cars a day"]', 1.4),
    `document.querySelector("#twin .links .solid").click()`,
    `{ const menu = document.querySelector("#twin select"); menu.value = "Water"; menu.dispatchEvent(new Event("change", { bubbles: true })); }`,
    `document.querySelector("#twin .breaks").closest("section").scrollIntoView()`,
  ),
  day: workshop(
    `document.querySelector("#workshop [data-twin]").click()`,
    slide('#twin input[aria-label="Cars a day"]', 1.4),
    `document.querySelector("#twin .links .solid").click()`,
    slide('#twin input[aria-label="How bad it is"]', 0.9),
    `{ const menu = document.querySelector("#twin select"); menu.value = "Mills"; menu.dispatchEvent(new Event("change", { bubbles: true })); }`,
    `document.querySelector("#twin .gauges + .aside").scrollIntoView()`,
  ),
  wear: workshop(
    `document.querySelector("#workshop [data-twin]").click()`,
    `[...document.querySelectorAll("#twin h3")].find((it) => it.textContent === "How long it lasts").scrollIntoView()`,
  ),
  transcript: async (visit) => {
    await visit.click("#intro [data-transcript]");
    await visit.settle();
  },
  zoo: zoo(1),
  zoo4: zoo(4),
  zoo6: zoo(6),
  truth: async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.settle();
  },
  gap: async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.tab.run(`{ const gap = document.querySelectorAll("#truth details")[5]; gap.open = true; gap.scrollIntoView(); }`);
    await visit.settle();
  },
  roadmap: async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.click("#truth [data-roadmap]");
    await visit.settle();
  },
  experiment: async (visit) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    await visit.click("#truth [data-roadmap]");
    await visit.tab.run(
      `{ const all = document.querySelectorAll("#roadmap details"); all[0].querySelectorAll(".what-if button")[1].click();
         const next = document.querySelectorAll("#roadmap details")[1]; next.open = true; next.scrollIntoView(); }`,
    );
    await visit.settle();
  },
  joints: bench("joints-computed"),
  loading: bench("loading-computed"),
  loaded: bench("loading-computed", slide(".trial .named input", 0.5)),
  blade: bench("faces-split"),
  bladed: bench("faces-split", `document.querySelectorAll(".trial fieldset input")[1].click()`, slide(".trial .named input", -1.5)),
  dirt: bench("dirt-counted"),
  stack: bench("stack-heated"),
  round: bench("layer-computed"),
  beginning: sight("The very first layer"),
  sides: sight("Growing a whole block"),
  machine: async (visit) => {
    await bench("layer-computed")(visit);
    await visit.tab.run(`document.querySelector('#roadmap [data-experiment="layer-computed"] .trial .bench-results').scrollIntoView()`);
    await Bun.sleep(600);
  },
  seal: bench("seal-measured"),
  mistakes: bench("rare-errors-computed"),
  idle: bench("idle-tools-computed"),
  gas: bench("pocket-computed"),
  chamber: bench("one-chamber"),
  grips: bench("grips-tested"),
  controller: bench("controller-designed"),
  gamma: bench("gamma-aged"),
  sliders: bench("sliding-marathon"),
  torn: bench("joints-torn"),
  silicon: bench("silicon-repeated"),
  diamond: bench("hydrogen-off-diamond"),
  motor: bench("motor-tested"),
  sparked: bench("motor-tested", slide(".trial .named input", 30)),
  pocket: bench("pocket-measured"),
  seat: bench("seating-measured"),
  landing: bench("carbon-on-diamond"),
  landed: bench("carbon-on-diamond", slide(".trial .named input", 100)),
  leaving: bench("crystal-cycled"),
  left: benchFrom("end", "crystal-cycled", `document.querySelectorAll(".trial fieldset input")[1].click()`, slide(".trial .named input", 100)),
  shake: bench("stiffness-computed"),
  shaken: bench("stiffness-computed", `document.querySelectorAll(".trial fieldset input")[1].click()`, slide(".trial .named input", 600)),
  grown: bench(
    "joints-computed",
    `document.querySelectorAll(".trial fieldset")[0].querySelectorAll("input")[2].click()`,
    `document.querySelectorAll(".trial fieldset")[1].querySelectorAll("input")[1].click()`,
    slide(".trial input[type=range]", -6),
  ),
  supposed: async (visit) => {
    await visit.tab.run(`document.querySelector("#open-truth").click()`);
    await visit.click("#truth [data-roadmap]");
    await visit.tab.run(`document.querySelector(".supposed").scrollIntoView()`);
    await visit.settle();
  },
};

/** Takes the chosen scenes on the chosen screens, in both colour schemes unless one is named. */
export async function shots(browser: Browser, url: string, folder: string, choice: Record<string, string>): Promise<void> {
  const pick = <T extends string>(list: string | undefined, all: T[]) => (list ? (list.split(",") as T[]) : all);
  const schemes = pick(choice.scheme, ["light", "dark"]);
  for (const screen of pick(choice.screens, Object.keys(SCREENS) as ScreenName[])) {
    for (const scheme of schemes) {
      const visit = await Visit.open(browser, url, { screen: SCREENS[screen], dark: scheme === "dark" });
      for (const scene of pick(choice.scenes, Object.keys(SCENES))) {
        if ((await visit.mode()) === "workshop") await visit.click("#workshop [data-go=tour]");
        await visit.tab.run(`document.querySelector(".sheet:not([inert]) .close")?.click()`);
        // Any other moment of the tour works as well, such as `t566`.
        await (SCENES[scene] ?? tour(Number(scene.slice(1))))(visit);
        const path = `${folder}/${screen}-${scheme}-${scene}.png`;
        await visit.tab.photograph(path);
        console.log(path);
      }
      for (const error of visit.tab.errors) console.log(`  ${screen} ${scheme}: ${error}`);
      await visit.close();
    }
  }
}
