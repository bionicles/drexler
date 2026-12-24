// Does the page do what it should, on every screen?

import timeline from "../../narration/timeline.json";
import type { Browser } from "./chrome";
import { SCREENS, Visit, type Screen, type Setting } from "./visit";

/** Everything a finger might aim at, if it is on screen now. */
const TARGETS = `[...document.querySelectorAll("button, select, input, summary, [role=slider]")]
  .filter((element) => element.checkVisibility({ visibilityProperty: true }) && !element.closest("[inert]"))`;

/** Lists what sticks out of the screen, is too small to touch, or hides under a notch. */
const LAYOUT = ({ width, height, safe }: Screen) => `(() => {
  const safe = ${JSON.stringify(safe ?? { top: 0, right: 0, bottom: 0, left: 0 })};
  const faults = [];
  const name = (element) => element.id || element.className || element.textContent.trim().slice(0, 30) || element.tagName;
  if (document.documentElement.scrollWidth > ${width}) faults.push("the page is " + document.documentElement.scrollWidth + " wide");
  for (const element of ${TARGETS}) {
    // A scrolling list may run off its own edge; everything else must fit.
    const box = (element.matches("input[type=radio]") ? element.parentElement : element).getBoundingClientRect();
    if (element.closest(".page, #products")) {
      if (box.height < 43.5) faults.push(name(element) + " is only " + box.height + " high");
      continue;
    }
    // Beside open notes, the controls have only their own part of the screen.
    const right = Math.min(${width} - safe.right, element.closest("#frame")?.getBoundingClientRect().right ?? Infinity);
    if (box.left < safe.left || box.right > right + 0.5 || box.top < safe.top || box.bottom > ${height} - safe.bottom + 0.5)
      faults.push(name(element) + " leaves the safe area: " + [box.left, box.top, box.right, box.bottom].map(Math.round));
    if (box.height < 43.5) faults.push(name(element) + " is only " + box.height + " high");
  }
  // The knob of the timeline may stand half its width over the end.
  for (const element of document.querySelectorAll("#frame *, .sheet:not([inert]) *"))
    if (element.checkVisibility() && element.scrollWidth > element.clientWidth + 1 && element.clientWidth && !element.matches("#products, #products *, .transport, .track, #scrubber, select, legend, svg *"))
      faults.push(name(element) + " spills over its edge");
  for (const foot of document.querySelectorAll(".foot"))
    if (foot.checkVisibility() && Math.abs(foot.getBoundingClientRect().bottom - ${height}) > 1) faults.push("the controls are not at the bottom");
  const boxes = ["#label", "#open-truth", ".foot"].flatMap((selector) => [...document.querySelectorAll(selector)])
    .filter((element) => element.checkVisibility()).map((element) => [name(element), element.getBoundingClientRect()]);
  for (const [a, p] of boxes) for (const [b, q] of boxes)
    if (a < b && p.left < q.right && q.left < p.right && p.top < q.bottom && q.top < p.bottom) faults.push(a + " overlaps " + b);
  return faults;
})()`;

/** Contrast of all visible text against the paper it is printed on, where it falls short of WCAG AA. */
const CONTRAST = `(() => {
  const canvas = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
  const luminance = (color, under) => {
    canvas.fillStyle = under; canvas.fillRect(0, 0, 1, 1);
    canvas.fillStyle = color; canvas.fillRect(0, 0, 1, 1);
    const [r, g, b] = [...canvas.getImageData(0, 0, 1, 1).data].map((v) => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const paper = getComputedStyle(document.body).backgroundColor;
  const faults = new Set();
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) {
    const element = texts.currentNode.parentElement;
    if (!texts.currentNode.data.trim() || !element.checkVisibility({ visibilityProperty: true }) || element.closest("[inert], script, style, option")) continue;
    let behind = element;
    while (behind && getComputedStyle(behind).backgroundColor === "rgba(0, 0, 0, 0)") behind = behind.parentElement;
    const ground = luminance(behind ? getComputedStyle(behind).backgroundColor : paper, paper);
    const text = luminance(getComputedStyle(element).color, paper);
    const ratio = (Math.max(text, ground) + 0.05) / (Math.min(text, ground) + 0.05);
    if (ratio < 4.5) faults.add(texts.currentNode.data.trim().slice(0, 30) + ": " + ratio.toFixed(2));
  }
  return [...faults];
})()`;

/** Room the present caption needs, and how far its words move when they light up, px. */
const CAPTION = `(() => {
  const box = document.querySelector("#caption");
  const words = [...box.querySelectorAll("span")];
  const places = () => words.map((word) => { const { left, top } = word.getBoundingClientRect(); return left + top; });
  const before = places();
  const lit = words.map((word) => word.className);
  words.forEach((word) => word.classList.add("said"));
  const after = places();
  words.forEach((word, index) => (word.className = lit[index]));
  return {
    text: words.map((word) => word.textContent).join(" "),
    spill: box.firstElementChild.getBoundingClientRect().height - box.clientHeight,
    shift: Math.max(...before.map((place, index) => Math.abs(place - after[index]))),
  };
})()`;

/** Compares the words lit with the words heard at the same instant; the largest lag either way, s. */
const SYNC = `new Promise((done) => {
  const voice = document.querySelector("#voice");
  const words = ${JSON.stringify(timeline.chapters.flatMap((chapter) => chapter.lines.flatMap((line) => line.words))).replaceAll("'", "’")};
  let worst = 0, seen = 0;
  const end = performance.now() + 12000;
  const look = () => {
    const lit = [...document.querySelectorAll("#caption .said")].at(-1);
    const heard = voice.currentTime;
    const said = words.filter(([, start]) => start <= heard).at(-1);
    if (lit && said && lit.textContent !== said[0]) {
      // How far is the clock from the nearest moment at which this word was the latest?
      const gaps = words.flatMap(([text, start], i) => text !== lit.textContent ? [] : [Math.max(start - heard, heard - (words[i + 1]?.[1] ?? Infinity), 0)]);
      worst = Math.max(worst, Math.min(...gaps));
    }
    seen++;
    if (performance.now() < end) requestAnimationFrame(look); else done({ worst, seen, heard });
  };
  look();
})`;

/** Runs every check and returns how many failed. */
export async function checks(browser: Browser, url: string): Promise<number> {
  let failures = 0;
  const check = async (name: string, setting: Setting, test: (visit: Visit) => Promise<void>) => {
    const visit = await Visit.open(browser, url, setting);
    try {
      await test(visit);
      expect(visit.tab.errors.length === 0, visit.tab.errors.join("\n"));
      console.log(`pass  ${name}`);
    } catch (reason) {
      failures++;
      console.log(`FAIL  ${name}\n      ${reason instanceof Error ? reason.message : reason}`);
    } finally {
      await visit.close();
    }
  };

  for (const [name, screen] of Object.entries(SCREENS)) {
    await check(`layout and contrast, ${name}`, { screen }, async (visit) => {
      const inspect = async (where: string) => {
        const faults = [...(await visit.tab.run<string[]>(LAYOUT(screen))), ...(await visit.tab.run<string[]>(CONTRAST))];
        expect(!faults.length, `${where}: ${faults.join("; ")}`);
      };
      for (const dark of [false, true]) {
        await visit.scheme(dark);
        await visit.settle();
        await inspect(`${await visit.mode()}, ${dark ? "dark" : "light"}`);
      }
      for (const t of [90, 160]) {
        await visit.goTo(t);
        await inspect(`tour at ${t} s`);
      }
      await visit.click("#open-truth");
      await visit.settle();
      await inspect("what's real");
      await visit.click("#truth [data-roadmap]");
      await visit.tab.run(`document.querySelector("#roadmap details").open = true`);
      await visit.settle();
      await inspect("what it would take");
      await visit.key("End");
      await visit.key("Escape");
      await visit.key("End");
      await visit.settle();
      await inspect("ending");
      await visit.click("#ending .solid");
      await visit.settle();
      await inspect("workshop");
      await visit.click("#open-plan");
      await visit.tab.run(`document.querySelector(".mixer details").open = true`);
      await visit.settle();
      await inspect("plan");
    });

    await check(`captions fit and stand still, ${name}`, { screen }, async (visit) => {
      const seen = new Set<string>();
      await visit.goTo(0);
      for (let t = 0; t < timeline.duration; t += 5) {
        await visit.time();
        const { text, spill, shift } = await visit.tab.run<{ text: string; spill: number; shift: number }>(CAPTION);
        seen.add(text);
        expect(spill <= 0.5, `"${text}" is ${spill} px too tall`);
        expect(shift < 0.01, `"${text}" moves ${shift} px`);
        await visit.key("ArrowRight");
      }
      expect(seen.size > 45, `only ${seen.size} captions seen`);
    });
  }

  await check("the voice, the captions and the clock agree", { screen: SCREENS.phone }, async (visit) => {
    await visit.click("#start");
    const early = await visit.tab.run<{ worst: number; seen: number; heard: number }>(SYNC);
    expect(early.heard > 10, `the voice only reached ${early.heard} s`);
    expect(early.worst < 0.1, `captions are ${early.worst} s off at the start`);
    await visit.goTo(180);
    await visit.click("#play");
    const later = await visit.tab.run<{ worst: number; heard: number }>(SYNC);
    expect(later.heard > 190, `after a jump the voice is at ${later.heard} s`);
    expect(later.worst < 0.1, `captions are ${later.worst} s off after a jump`);
    console.log(`      furthest apart: ${Math.max(early.worst, later.worst).toFixed(3)} s`);
  });

  await check("the timeline works by keyboard", { screen: SCREENS.desktop }, async (visit) => {
    await visit.goTo(0);
    const at = async (t: number, after: string) => {
      const time = await visit.time();
      expect(Math.abs(time - t) <= 1, `after ${after} the time is ${time}, not ${t}`);
    };
    await visit.key("ArrowRight", 3);
    await at(15, "three arrows right");
    await visit.key("ArrowLeft");
    await at(10, "an arrow left");
    await visit.key("PageUp");
    await at(timeline.chapters[1]!.start, "page up");
    await visit.key("PageDown");
    await at(0, "page down");
    await visit.key("End");
    await at(timeline.duration, "end");
    expect((await visit.mode()) === "ending", "the end of the tour is not marked");
    await visit.key("Home");
    await at(0, "home");
    await visit.key(" ");
    await Bun.sleep(2500);
    const time = await visit.time();
    expect(time >= 1 && time <= 4, `space did not start the tour: ${time} s`);
    await visit.key(" ");
    const [a, b] = [await visit.time(), (await Bun.sleep(1200), await visit.time())];
    expect(a === b, "space did not stop the tour");
    const text = await visit.tab.run<string>(`document.querySelector("#scrubber").getAttribute("aria-valuetext")`);
    expect(/second.*Press the button/.test(text), `the slider reads "${text}"`);
  });

  await check("the timeline works by finger", { screen: SCREENS.desktop }, async (visit) => {
    await visit.goTo(0);
    const middle = (chapter: number) =>
      visit.tab.run<[number, number]>(
        `(({ left, top, width }) => [left + width / 2, top + 2])(document.querySelectorAll(".bar")[${chapter}].getBoundingClientRect())`,
      );
    await visit.drag([await middle(0), await middle(2), await middle(5)]);
    const time = await visit.time();
    const wanted = (timeline.chapters[5]!.start + timeline.chapters[6]!.start) / 2;
    expect(Math.abs(time - wanted) < 2, `the middle of the sixth chapter is ${wanted} s, not ${time} s`);
  });

  await check("the picture turns, and comes back", { screen: SCREENS.desktop }, async (visit) => {
    await visit.goTo(45);
    const shape = () => visit.tab.run<number[]>(THUMBNAIL);
    const before = await shape();
    await visit.drag([[700, 300], [760, 310], [860, 320], [960, 330]]);
    await visit.settle();
    const turned = difference(before, await shape());
    expect(turned > 4, `dragging changed the picture by only ${turned}`);
    await visit.tab.run(`document.querySelector("#canvas").focus()`);
    await visit.key("0");
    await Bun.sleep(4000);
    const left = difference(before, await shape());
    expect(left < 0.35 * turned, `the view did not come back: ${left} of ${turned}`);
  });

  await check("the roadmap answers to money and to results", { screen: SCREENS.phone }, async (visit) => {
    await visit.goTo(0);
    await visit.click("#open-truth");
    await visit.click("#truth [data-roadmap]");
    const listed = () =>
      visit.tab.run<string[]>(`[...document.querySelectorAll("#roadmap details")].map((it) => it.dataset.experiment)`);
    const spend = (power: number) =>
      visit.tab.run(
        `{ const budget = document.querySelector("#budget"); budget.value = ${power}; budget.dispatchEvent(new Event("input", { bubbles: true })); }`,
      );
    const bring = (experiment: string, news: number) =>
      visit.tab.run(`document.querySelectorAll('#roadmap [data-experiment="${experiment}"] .what-if button')[${news}].click()`);
    await spend(4.5);
    const few = (await listed()).length;
    await spend(7.4);
    const all = await listed();
    expect(few > 0 && few < all.length, `${few} experiments for little money, ${all.length} for much`);
    expect(all.includes("carbon-on-diamond"), "all the money does not pay for carbon on diamond");
    await bring("hydrogen-off-diamond", 1);
    const after = await listed();
    expect(!after.includes("carbon-on-diamond"), "bad news from diamond does not stop what builds on it");
    const said = await visit.tab.run<string>(`document.querySelector("#roadmap .supposed + .aside").textContent`);
    expect(said.includes("Put carbon on diamond"), `the page says "${said}"`);
    await visit.tab.run(`document.querySelector("#roadmap .supposed button").click()`);
    expect((await listed()).join() === all.join(), "taking a result back does not bring the plan back");
  });

  await check("free play", { screen: SCREENS.phone }, async (visit) => {
    await visit.goTo(0);
    await visit.click("#to-workshop");
    await visit.click("#open-plan");
    await visit.settle();
    const weight = () => visit.tab.run<string>(`document.querySelectorAll("#plan .figures dd")[1].firstChild.textContent`);
    const before = await weight();
    await visit.tab.run(`{ const fill = document.querySelector(".mixer input"); fill.value = 0.5; fill.dispatchEvent(new Event("input", { bubbles: true })); }`);
    const after = await weight();
    expect(before !== after, `a more solid frame still weighs ${after}`);
    await visit.key("Escape");
    await visit.tab.run(`{ const zoom = document.querySelector("#zoom"); zoom.value = 6; zoom.dispatchEvent(new Event("input")); }`);
    await Bun.sleep(2500);
    const place = await visit.tab.run<string>(`document.querySelector("#place").textContent`);
    expect(place.startsWith("Stage 7 of"), `looking closer shows ${place}`);
    await visit.tab.run(`document.querySelectorAll("#design input")[2].click()`);
    await visit.settle();
    const [both, still] = await visit.tab.run<[string, boolean]>(`[document.querySelector("#place").textContent, document.querySelector("#zoom").disabled]`);
    expect(both.startsWith("Arms above") && still, `comparing shows ${both}, and the magnifier is ${still ? "off" : "on"}`);
    await visit.tab.run(`document.querySelectorAll("#design input")[1].click()`);
    await visit.settle();
    const time = await visit.tab.run<string>(`document.querySelector("#plan .figures dd").firstChild.textContent`);
    expect(time === "12 seconds", `on a line, a car takes ${time}`);
    await visit.tab.run(`document.querySelectorAll("#direction input")[1].click()`);
    await visit.settle();
    const pace = await visit.tab.run<string>(`document.querySelector("#pace").textContent`);
    expect(pace.startsWith("Backwards"), `recycling reads "${pace}"`);
    for (let style = 0; style < 4; style++) {
      await visit.tab.run(`{ const styles = document.querySelector("#style"); styles.selectedIndex = ${style}; styles.dispatchEvent(new Event("change")); }`);
      await Bun.sleep(700);
    }
  });

  await check(
    "the picture comes back after the system takes the graphics device",
    { screen: SCREENS.phone, before: KEEP_DEVICE },
    async (visit) => {
      await visit.goTo(45);
      await visit.tab.run(`globalThis.device.destroy(), globalThis.device = undefined`);
      await visit.tab.until(`globalThis.device`, 20);
      await visit.settle();
      const picture = await visit.tab.run<number[]>(THUMBNAIL);
      expect(Math.max(...picture) - Math.min(...picture) > 40, "the picture stays blank");
    },
  );

  await check("the tour runs without its voice", { screen: SCREENS.phone, blocked: ["*narration*"] }, async (visit) => {
    await visit.click("#start");
    await Bun.sleep(4000);
    const time = await visit.time();
    expect(time >= 2 && time <= 5, `after four seconds the tour is at ${time} s`);
    visit.tab.errors.splice(0);
  });

  await check(
    "without WebGPU there are words, voice and a still picture",
    { screen: SCREENS.phone, before: `delete Navigator.prototype.gpu;` },
    async (visit) => {
      const text = await visit.tab.run<string>(`document.querySelector("#notice").innerText`);
      expect(/Safari 26.*Chrome/.test(text), `the notice reads "${text}"`);
      const hidden = `document.querySelector("#picture").getBoundingClientRect().bottom - document.querySelector("#" + document.body.dataset.mode).getBoundingClientRect().top`;
      expect(Math.abs(await visit.tab.run<number>(hidden)) < 1, "the text covers the picture before the tour");
      await visit.click("#start");
      await Bun.sleep(3000);
      expect((await visit.time()) >= 2, "the tour does not run");
      expect(Math.abs(await visit.tab.run<number>(hidden)) < 1, "the text covers the picture during the tour");
      expect(!(await visit.tab.run<boolean>(`document.querySelector("#to-workshop").checkVisibility()`)), "free play is offered but cannot work");
    },
  );

  console.log(failures ? `${failures} failed` : "all passed");
  return failures;
}

/** Keeps the graphics device within reach of the test. */
const KEEP_DEVICE = `
const request = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (options) {
  return (globalThis.device = await request.call(this, options));
};`;

/** The picture at 32 × 32, as brightness. */
const THUMBNAIL = `new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => {
  const small = new OffscreenCanvas(32, 32).getContext("2d");
  small.drawImage(document.querySelector("#canvas"), 0, 0, 32, 32);
  done([...small.getImageData(0, 0, 32, 32).data].filter((_, index) => index % 4 === 1));
})))`;

function difference(a: number[], b: number[]): number {
  return a.reduce((sum, value, index) => sum + Math.abs(value - b[index]!), 0) / a.length;
}

function expect(condition: boolean, otherwise: string): asserts condition {
  if (!condition) throw new Error(otherwise);
}
