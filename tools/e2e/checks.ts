// Does the page do what it should, on every screen?

import timeline from "../../narration/timeline.json";
import { minutes } from "../../web/src/format";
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
    const box = (element.matches("input[type=radio], input[type=checkbox]") ? element.parentElement : element).getBoundingClientRect();
    if (element.closest(".page, #products")) {
      if (box.height < 43.5) faults.push(name(element) + " is only " + box.height + " high");
      continue;
    }
    // Beside open notes, the controls have only their own part of the screen.
    const right = Math.min(${width} - safe.right, element.closest("#frame")?.getBoundingClientRect().right ?? Infinity);
    if (box.left < safe.left || box.right > right + 0.5 || box.top < safe.top || box.bottom > ${height} - safe.bottom + 0.5)
      faults.push(name(element) + " leaves the safe area: " + [box.left, box.top, box.right, box.bottom].map(Math.round));
    // The boxes on the map get small, but one can tap them in the picture too.
    if (box.height < 43.5 && !element.closest("#boxes")) faults.push(name(element) + " is only " + box.height + " high");
  }
  // The knob of the timeline may stand half its width over the end, and so may the numbers at both ends of a scale.
  for (const element of document.querySelectorAll("#frame *, .sheet:not([inert]) *"))
    if (element.checkVisibility() && element.scrollWidth > element.clientWidth + 1 && element.clientWidth && !element.matches("#products, #products *, .transport, .track, #scrubber, .stations .ticks, select, legend, svg *"))
      faults.push(name(element) + " spills over its edge");
  for (const foot of document.querySelectorAll(".foot"))
    if (foot.checkVisibility() && Math.abs(foot.getBoundingClientRect().bottom - ${height}) > 1) faults.push("the controls are not at the bottom");
  const boxes = ["#label", "#open-truth", "#open-map", "#recentre", "#notice", ".foot"].flatMap((selector) => [...document.querySelectorAll(selector)])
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
  // Words can only change when a picture is drawn. So a slow picture shows them late by as long as it took, and that is not the
  // clock's fault: it is counted apart.
  let worst = 0, seen = 0, slowest = 0, before = voice.currentTime;
  const end = performance.now() + 12000;
  const look = () => {
    const lit = [...document.querySelectorAll("#caption .said")].at(-1);
    const heard = voice.currentTime;
    const took = Math.max(0, heard - before);
    before = heard;
    slowest = Math.max(slowest, took);
    const said = words.filter(([, start]) => start <= heard).at(-1);
    if (lit && said && lit.textContent !== said[0]) {
      // How far is the clock from the nearest moment at which this word was the latest?
      const gaps = words.flatMap(([text, start], i) => text !== lit.textContent ? [] : [Math.max(start - heard, heard - (words[i + 1]?.[1] ?? Infinity), 0)]);
      worst = Math.max(worst, Math.min(...gaps) - took);
    }
    seen++;
    if (performance.now() < end) requestAnimationFrame(look); else done({ worst, seen, heard, slowest });
  };
  look();
})`;

/** Runs every check, or those with `only` in their names, and returns how many failed. */
export async function checks(browser: Browser, url: string, only = ""): Promise<number> {
  let failures = 0;
  const check = async (name: string, setting: Setting, test: (visit: Visit) => Promise<void>) => {
    if (!name.includes(only)) return;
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
      await visit.click("#workshop [data-twin]");
      await visit.settle();
      await inspect("control room");
      await visit.key("Escape");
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
    const early = await visit.tab.run<{ worst: number; heard: number; slowest: number }>(SYNC);
    expect(early.heard > 10, `the voice only reached ${early.heard} s`);
    expect(early.worst < 0.1, `captions are ${early.worst} s off at the start`);
    await visit.goTo(180);
    await visit.click("#play");
    const later = await visit.tab.run<{ worst: number; heard: number; slowest: number }>(SYNC);
    expect(later.heard > 190, `after a jump the voice is at ${later.heard} s`);
    expect(later.worst < 0.1, `captions are ${later.worst} s off after a jump`);
    const [apart, slowest] = [Math.max(early.worst, later.worst), Math.max(early.slowest, later.slowest)];
    console.log(`      furthest apart: ${apart.toFixed(3)} s, slowest picture: ${slowest.toFixed(3)} s`);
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
    const shape = () => thumbnail(visit);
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

  await check("the contents lead to every chapter", { screen: SCREENS.phone }, async (visit) => {
    await visit.click("#open-map");
    const entries = await visit.tab.run<number>(`document.querySelectorAll(".contents button").length`);
    expect(entries === timeline.chapters.length, `there are ${entries} entries for ${timeline.chapters.length} chapters`);
    const lost = await visit.tab.run<string>(`[...document.querySelectorAll(".plan .dot")].filter((dot) => dot.style.left === "0%").map((dot) => dot.title).join()`);
    expect(!lost, `the plan does not say where these are: ${lost}`);
    for (const chapter of [3, 8]) {
      await visit.tab.run(`document.querySelectorAll(".contents button")[${chapter}].click()`);
      const [there, start] = [await visit.time(), timeline.chapters[chapter]!.start];
      expect(Math.abs(there - start) < 2, `chapter ${chapter + 1} leads to ${there} s, not ${start} s`);
      expect((await visit.mode()) === "tour", "it is not in the tour");
      await visit.click("#open-map");
    }
  });

  await check("one can slide the picture, and leap into boxes", { screen: SCREENS.desktop }, async (visit) => {
    await visit.goTo(0);
    await visit.click("#to-workshop");
    await visit.settle();
    const depth = () => visit.tab.run<number>(`document.querySelector("#zoom").valueAsNumber`);
    const marked = () => visit.tab.run<string>(`document.querySelector("#boxes [aria-current]").getAttribute("aria-label")`);
    await visit.click("#run");
    await visit.settle();
    const before = await thumbnail(visit);
    await visit.drag([[700, 300], [760, 320], [860, 340]], 20, "right");
    await visit.settle();
    const slid = difference(before, await thumbnail(visit));
    expect(slid > 4, `sliding changed the picture by only ${slid}`);
    const offered = () => visit.tab.run<boolean>(`!document.querySelector("#recentre").hidden`);
    expect(await offered(), "there is no way back");
    // Pictures also differ when a busy computer draws them more coarsely. So the page tells how far aside its camera is.
    const aside = () => visit.tab.run<number>(`Math.hypot(...[..."xyz"].map((way) => Number(document.querySelector("#trace").textContent.match(new RegExp(" " + way + "=([^ ]+)"))?.[1] ?? 0)))`);
    expect((await aside()) > 0.05, `the page says that its camera is aside by only ${await aside()}`);
    await visit.click("#recentre");
    // It glides. On a busy computer, that takes longer.
    let back = Infinity;
    for (let wait = 0; wait < 15 && back > 0.01; wait++) {
      await Bun.sleep(2000);
      back = await aside();
    }
    expect(back <= 0.01 && !(await offered()), `it comes back to within ${back}`);
    // On the map: the lowest of the three boxes behind the first chamber.
    await visit.tab.run(`document.querySelector("#boxes button:nth-child(2)").click()`);
    await visit.settle();
    expect((await depth()) === 1 && (await marked()) === "Stage 2, below", `the map leads to ${await marked()}`);
    // In the picture: a box to the left of the one in view, which is in the middle.
    await visit.tapTwice(420, 330);
    await visit.settle();
    expect((await depth()) >= 1 && (await marked()) !== "Stage 2, below", `a double tap leads to ${await marked()}`);
    // From wherever that is, one tap leads back to the first chamber.
    await visit.click("#map-top");
    await visit.settle();
    expect((await depth()) === 0 && (await marked()) === "Stage 1", `the button leads to ${await marked()}`);
  });

  await check("the tour runs as fast as the viewer likes, and the page remembers", { screen: SCREENS.phone }, async (visit) => {
    const set = (speed: number) =>
      visit.tab.run(`{ const menu = document.querySelector("#speed"); menu.value = "${speed}"; menu.dispatchEvent(new Event("change", { bubbles: true })); }`);
    const rate = () => visit.tab.run<number>(`document.querySelector("#voice").playbackRate`);
    expect((await rate()) === 1.5, `it begins at ${await rate()}`);
    await set(3);
    const said = await visit.tab.run<string>(`document.querySelector("#ready").textContent`);
    expect(said === `${minutes(timeline.duration / 3)}, with sound`, `at three times the speed it says "${said}"`);
    await visit.click("#start");
    await visit.tab.until(`document.querySelector("#voice").currentTime > 1`);
    const told = () => visit.tab.run<number>(`document.querySelector("#voice").currentTime`);
    const [before, begun] = [await told(), performance.now()];
    await Bun.sleep(3000);
    const pace = ((await told()) - before) / ((performance.now() - begun) / 1000);
    expect(pace > 2.4 && pace < 3.5, `the voice runs at ${pace.toFixed(2)}`);
    expect((await visit.tab.run<string>(`localStorage.getItem("speed")`)) === "3", "the choice is forgotten");
    await visit.tab.run(`localStorage.removeItem("speed")`);
  });

  await check("a joint can be torn on its test bench", { screen: SCREENS.phone }, async (visit) => {
    const { run, said, choose, slide } = await openBench(visit, "joints-computed");
    const bare = await said();
    expect(bare[1] === "Not enough", `a centimetre of capped diamond says: ${bare.join(", ")}`);
    await choose(0, 2);
    expect((await said())[1] === "Not enough", "a millimetre crack in the full seam should fail");
    await slide(0, -6);
    const grown = await said();
    expect(grown[1] === "Enough", `a micrometre of grown seam says: ${grown.join(", ")}`);
    // It stays as it is when the plan changes around it.
    await visit.tab.run(`document.querySelectorAll('#roadmap [data-experiment="stiffness-computed"] .what-if button')[0].click()`);
    await visit.settle();
    expect((await said()).join() === grown.join(), "the bench is set up afresh when the plan changes");
    await run(`querySelector(".trial").scrollIntoView()`);
    await Bun.sleep(400);
    const drawn = await run<string>(`querySelector("canvas").toDataURL()`);
    const empty = await run<string>(`querySelector("canvas").cloneNode().toDataURL()`);
    expect(drawn !== empty, "nothing is drawn");
  });

  await check("a colder tool misses less on its test bench", { screen: SCREENS.phone }, async (visit) => {
    const { said, slide } = await openBench(visit, "stiffness-computed");
    const warm = (await said())[1]!;
    expect(warm.startsWith("once in"), `at room temperature it misses ${warm}`);
    await slide(0, 77);
    const cold = (await said())[1]!;
    expect(cold === "practically never", `at 77 K it misses ${cold}`);
  });

  await check("a molecule can be followed on to a tool on its test bench", { screen: SCREENS.phone }, async (visit) => {
    const { run, slide } = await openBench(visit, "loading-computed");
    const says = () => run<string>('querySelector(".trial [aria-live]").textContent');
    expect((await says()).includes("Picture 1 lies 0.000 eV"), `at first: ${await says()}`);
    await slide(0, 3);
    expect((await says()).includes("Picture 3 lies"), `further on: ${await says()}`);
  });

  await check("a tool lays a pair on its test bench, fast enough only if it is hot", { screen: SCREENS.phone }, async (visit) => {
    const { said, told, slide } = await openBench(visit, "carbon-on-diamond");
    expect((await said())[2]!.startsWith("No"), `in a warm mill: ${(await said()).join(", ")}`);
    await slide(0, 90);
    expect((await told()).includes("All four bonds"), `at the bottom: ${await told()}`);
    await slide(0, 100);
    expect((await told()).includes("pulled off"), `at the end: ${await told()}`);
    await slide(1, 420);
    expect((await said())[2]!.startsWith("Yes"), `at 420 K: ${(await said()).join(", ")}`);
  });

  await check("a blade between two plates tells how strongly they hold", { screen: SCREENS.phone }, async (visit) => {
    const { said, told, slide } = await openBench(visit, "faces-split");
    const usual = await said();
    expect(usual[0]!.endsWith(" cm") && usual[2]!.startsWith("Yes"), `usually: ${usual.join(", ")}`);
    await slide(0, -3);
    expect((await said())[2]!.startsWith("No"), `with weak faces: ${(await said()).join(", ")}`);
    await slide(1, -6);
    await slide(2, 1);
    await slide(0, 0);
    expect((await told()).includes("too short"), `a thin blade between thick plates: ${await told()}`);
  });

  await check("dirt spoils large joints on its test bench", { screen: SCREENS.phone }, async (visit) => {
    const { said, slide } = await openBench(visit, "dirt-counted");
    const usual = await said();
    expect(usual[0] === "37%" && usual[1] === "2.7 times", `usually: ${usual.join(", ")}`);
    await slide(1, -2);
    expect((await said())[0] === "99%", `small joints: ${(await said()).join(", ")}`);
    await slide(0, -0.5);
    expect((await said())[2] === "Clean enough", `with little dust: ${(await said()).join(", ")}`);
  });

  await check("heat, a motor, a trap and a groove can be tried on their test benches", { screen: SCREENS.phone }, async (visit) => {
    const stack = await openBench(visit, "stack-heated");
    const through = (await stack.said())[0]!;
    await stack.slide(0, 8);
    expect((await stack.said())[0] !== through && (await stack.said())[3]!.startsWith("Yes"), `with good contacts: ${(await stack.said()).join(", ")}`);
    const motor = await openBench(visit, "motor-tested");
    expect((await motor.said())[2]!.startsWith("Below"), `at a low voltage: ${(await motor.said()).join(", ")}`);
    await motor.slide(0, 60);
    expect((await motor.said())[2]!.startsWith("At or above"), `at a high voltage: ${(await motor.said()).join(", ")}`);
    const pocket = await openBench(visit, "pocket-measured");
    const admitted = async () => Number.parseFloat((await pocket.said())[3]!);
    const usual = await admitted();
    await pocket.slide(1, 0.002);
    expect((await admitted()) < usual, `if fewer hits stick, ${await admitted()}% of the strips pass instead of ${usual}%`);
    await pocket.slide(3, 0);
    expect((await pocket.run<string>('querySelector(".trial").textContent')).includes("Over the allowance"), "a check that misses every fault lets too many through");
    const seat = await openBench(visit, "seating-measured");
    expect((await seat.said())[3]!.startsWith("No"), `with specks of a third of a micron: ${(await seat.said()).join(", ")}`);
    await seat.slide(3, -7.5);
    expect((await seat.said())[3]!.startsWith("Yes"), `with much finer ones: ${(await seat.said()).join(", ")}`);
    await seat.slide(2, 1.2);
    expect((await seat.said())[0]!.startsWith("None") === false, `on a steep slope: ${(await seat.said()).join(", ")}`);
    await seat.slide(1, 20);
    expect((await seat.said())[0]!.startsWith("None"), `on a gentle slope that rubs: ${(await seat.said()).join(", ")}`);
  });

  await check("the whole round of a tool runs on its test bench, and a seal holds", { screen: SCREENS.phone }, async (visit) => {
    const round = await openBench(visit, "layer-computed");
    await round.choose(0, 1);
    await round.slide(0, 2);
    expect((await round.told()).includes("already touch the head"), `ring closure has its own pictures: ${await round.told()}`);
    for (const step of [3, 4]) {
      await round.slide(0, step);
      expect((await round.said())[0] === "Not known", "missing transfer has no measured barrier");
    }
    await round.slide(0, 5);
    expect((await round.told()).includes("tilts twelve degrees"), `the third pair lands: ${await round.told()}`);
    await round.slide(0, 6);
    expect((await round.told()).includes("guided"), `on the small piece, the lower bonds needed help: ${await round.told()}`);
    const before = await round.run<string>('querySelector(".bench-results").textContent');
    await round.slide(1, 1);
    const after = await round.run<string>('querySelector(".bench-results").textContent');
    expect(after !== before && after.includes("×"), "pushing changes the time but still misses the deadline");
    const readings = await round.said();
    expect(readings[3] === "Not known" && readings[4]!.endsWith("%"), "only the listed tests have a score");
    await round.choose(0, 0);
    await round.run(`querySelector(".trial canvas").scrollIntoView()`);
    await visit.tab.until(`document.querySelector('#roadmap [data-experiment="layer-computed"] .trial .named input').value !== "6"`);
    const seal = await openBench(visit, "seal-measured");
    const left = async () => Number.parseFloat((await seal.run<string>('querySelector(".trial [aria-live]").textContent')).match(/uses ([\d.,]+)%/)![1]!.replaceAll(",", ""));
    expect((await left()) < 100, `well pumped, the gas uses ${await left()}% of the allowance`);
    await seal.slide(0, 0);
    expect((await left()) > 100, `hardly pumped, it uses only ${await left()}%`);
  });

  await check("rare mistakes and a hundred places can be tried on their test benches", { screen: SCREENS.phone }, async (visit) => {
    const { said, slide } = await openBench(visit, "rare-errors-computed");
    expect((await said())[3]!.startsWith("No"), `a quarter of an electronvolt: ${(await said()).join(", ")}`);
    await slide(1, 0.9);
    expect((await said())[3]!.startsWith("Yes"), `more than half of one: ${(await said()).join(", ")}`);
    await slide(2, 1500);
    expect((await said())[3]!.startsWith("No"), `the same in the heat: ${(await said()).join(", ")}`);
    const torn = await openBench(visit, "joints-torn");
    expect((await torn.said())[2]!.startsWith("Yes"), `a joint: ${(await torn.said()).join(", ")}`);
    await torn.slide(0, 0);
    expect((await torn.said())[2]!.startsWith("No"), "one joule per square metre is too weak for the seam");
    const silicon = await openBench(visit, "silicon-repeated");
    await silicon.slide(0, 1);
    expect((await silicon.said())[3] === "nearly always", `if every try works: ${(await silicon.said()).join(", ")}`);
    await silicon.run(`querySelector(".trial").scrollIntoView()`);
    await visit.tab.until(`document.querySelectorAll('#roadmap [data-experiment="silicon-repeated"] .trial dd')[2].textContent === "Passed"`);
  });

  await check("every experiment on the plan can be tried", { screen: SCREENS.phone }, async (visit) => {
    const idle = await openBench(visit, "idle-tools-computed");
    expect((await idle.said())[3]!.startsWith("Yes"), `quick tools: ${(await idle.said()).join(", ")}`);
    await idle.slide(0, -5);
    expect((await idle.said())[3]!.startsWith("No"), `slow ones: ${(await idle.said()).join(", ")}`);
    const grips = await openBench(visit, "grips-tested");
    await grips.slide(0, -5);
    expect((await grips.said())[3]!.startsWith("Yes"), `four pad pairs with a 10 µm flaw: ${(await grips.said()).join(", ")}`);
    await grips.choose(1, 1);
    expect((await grips.said())[3]!.startsWith("No"), `the same at the pace of the film: ${(await grips.said()).join(", ")}`);
    await grips.choose(1, 0);
    await grips.slide(1, 3);
    expect((await grips.said())[3]!.includes("hardly lets go"), `one pad pair left: ${(await grips.said()).join(", ")}`);
    await grips.choose(0, 1);
    expect((await grips.said())[3]!.startsWith("No"), `charged strips: ${(await grips.said()).join(", ")}`);
    const steered = await openBench(visit, "controller-designed");
    expect((await steered.said())[0]!.includes("too far"), `a smooth motion: ${(await steered.said()).join(", ")}`);
    await steered.choose(0, 1);
    expect((await steered.said())[0]!.includes("catches"), `one that fits the arm: ${(await steered.said()).join(", ")}`);
    const rays = await openBench(visit, "gamma-aged");
    expect((await rays.said())[3]!.startsWith("Yes"), `few flaws: ${(await rays.said()).join(", ")}`);
    const chamber = await openBench(visit, "one-chamber");
    expect((await chamber.said())[3]!.includes("900,000"), `what it tells: ${(await chamber.said()).join(", ")}`);
    const gas = await openBench(visit, "pocket-computed");
    await gas.run(`querySelector(".trial").scrollIntoView()`);
    const share = async () => Number.parseFloat((await gas.run<string>('querySelector(".trial [aria-live]").textContent')).match(/uses ([\d.,]+)%/)![1]!.replaceAll(",", ""));
    const usual = await share();
    await gas.slide(0, 1.1);
    expect((await share()) > usual, `held more weakly, lost molecules use ${await share()}% of the allowance instead of ${usual}%`);
    const without = await visit.tab.run<number>(`[...document.querySelectorAll("#roadmap [data-experiment]")].filter((it) => !it.querySelector(".trial") && ![...it.querySelectorAll("button")].some((all) => all.textContent === "Try it here")).length`);
    expect(without === 0, `${without} experiments have no bench`);
  });

  // What an entry of the list of gaps shows if one asks it to, and what is said there after its only slider has moved.
  const sight = async (visit: Visit, title: string) => {
    await visit.goTo(290);
    await visit.click("#open-truth");
    const entry = `[...document.querySelectorAll("#truth details")].find((it) => it.textContent.includes("${title}"))`;
    await visit.tab.run(`{ const it = ${entry}; it.open = true; it.querySelector("button").click(); }`);
    await visit.tab.until(`!!${entry}.querySelector(".trial canvas")`);
    return async (value?: number) => {
      if (value !== undefined) await visit.tab.run(`{ const it = ${entry}.querySelector(".trial:last-of-type input"); it.value = ${value}; it.dispatchEvent(new Event("input", { bubbles: true })); }`);
      return visit.tab.run<string>(`${entry}.querySelector(".trial dd").textContent`);
    };
  };

  await check("one can see how a block begins", { screen: SCREENS.phone }, async (visit) => {
    const said = await sight(visit, "The very first layer");
    expect((await said()).startsWith("4 layers"), `eight half rows apart: ${await said()}`);
    expect((await said(16)).startsWith("8 layers"), `twice as far: ${await said()}`);
  });

  await check("one can see why the ends of a block should lean", { screen: SCREENS.phone }, async (visit) => {
    const said = await sight(visit, "Growing a whole block");
    expect((await said()) === "25%", `four layers out, four back: ${await said()}`);
    expect((await said(1)) === "100%", `upright: ${await said()}`);
  });

  await check("hydrogen goes over to the crystal on its test bench, and leaves when that is hot", { screen: SCREENS.phone }, async (visit) => {
    const { said, told, slide } = await openBench(visit, "crystal-cycled");
    await slide(0, 100);
    const hot = (await said()).join(" | ");
    expect((await told()).includes("has bonded to the crystal") && hot.includes("milliseconds"), `at 550 degrees: ${hot}`);
    await slide(1, 300);
    const cool = (await said()).join(" | ");
    expect(!cool.includes("milliseconds") && !cool.includes("microseconds"), `at 300 degrees: ${cool}`);
  });

  await check("the control room forecasts, plans and finds what is broken", { screen: SCREENS.phone }, async (visit) => {
    await visit.goTo(0);
    await visit.click("#to-workshop");
    await visit.click("#workshop [data-twin]");
    await visit.settle();
    const text = (selector: string) => visit.tab.run<string>(`document.querySelector("#twin ${selector}").textContent`);
    const slide = (selector: string, value: number) =>
      visit.tab.run(`{ const slider = document.querySelector('#twin ${selector}'); slider.value = ${value}; slider.dispatchEvent(new Event("input", { bubbles: true })); }`);
    const limit = async () => Number.parseFloat((await text(".lead")).match(/limit at ([\d.]+) cars/)?.[1] ?? "");
    expect((await limit()) >= 1, `at a car a day it says "${await text(".lead")}"`);
    // A bar that nobody can see is no bar.
    const bars = await visit.tab.run<number[]>(`[...document.querySelectorAll("#twin .level i")].map((bar) => bar.getBoundingClientRect().width * bar.getBoundingClientRect().height)`);
    expect(bars.length === 4 && bars.every((area) => area > 100), `the bars cover ${bars.join(", ")} px²`);
    await slide('input[aria-label="Cars a day"]', 1.3);
    expect((await limit()) < 20, `at twenty a day it says "${await text(".lead")}"`);
    await visit.tab.run(`document.querySelector("#twin .links .solid").click()`);
    expect((await limit()) >= 19.9, `after its own changes it says "${await text(".lead")}"`);
    const ticked = await visit.tab.run<number>(`document.querySelectorAll("#twin [data-change]:checked").length`);
    expect(ticked >= 2, `only ${ticked} changes are ticked`);
    // With a spare beside every nine, mills last for a year, and without one they don't.
    const lost = async () => Number.parseFloat((await text('.choice:has(input:not([data-change])) + p')).match(/([\d.]+)% of shelves/)![1]!);
    await slide('input[aria-label="How often mills are replaced"]', 1);
    expect((await lost()) <= 1, `after a year with spares ${await lost()}% of the shelves are lost`);
    await visit.tab.run(`[...document.querySelectorAll("#twin .choice")].find((it) => it.textContent.includes("spare mill")).click()`);
    expect((await lost()) > 1, `without spares only ${await lost()}%`);
    const breaks = (fault: string) =>
      visit.tab.run(`{ const menu = document.querySelector("#twin select"); menu.value = "${fault}"; menu.dispatchEvent(new Event("change", { bubbles: true })); }`);
    for (const [fault, words] of [["Water", "water"], ["Mills", "mills"], ["Arms", "arms"], ["Seals", "leaks"]] as const) {
      await breaks(fault);
      expect((await text(".gauges + .aside")).toLowerCase().includes(words), `with ${fault} broken it says "${await text(".gauges + .aside")}"`);
    }
    // The day it happened: a curve that can be read, and a story with a time in it.
    const curve = await visit.tab.run<number>(`document.querySelector("#twin .plot polyline").getBoundingClientRect().width`);
    expect(curve > 200, `the curve is ${curve} px wide`);
    expect(/knows by 8:\d\d/.test(await text(".day .aside")), `the day is told as "${await text(".day .aside")}"`);
    expect((await text(".day output")).includes("12:00"), `the pointer reads "${await text(".day output")}"`);
  });

  await check("the roadmap answers to money and to results", { screen: SCREENS.phone }, async (visit) => {
    await visit.goTo(0);
    await visit.click("#open-truth");
    await visit.click("#truth [data-roadmap]");
    // What the plan buys: below that, there are benches of others to try.
    const listed = () =>
      visit.tab.run<string[]>(`[...document.querySelectorAll("#roadmap details:has(.what-if)")].map((it) => it.dataset.experiment)`);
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
    expect(await visit.tab.run<boolean>(`document.activeElement.matches('#roadmap .supposed [data-experiment="hydrogen-off-diamond"] button')`), "the focus is lost after a result");
    const spoken = await visit.tab.run<string>(`document.querySelector("#budget").getAttribute("aria-valuetext")`);
    expect(spoken === "$25 million", `the budget is read as "${spoken}"`);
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
    await visit.tab.run(`globalThis.kept = document.querySelectorAll("#plan .figures dd")[1]`);
    const weight = () => visit.tab.run<string>(`document.querySelectorAll("#plan .figures dd")[1].firstChild.textContent`);
    const before = await weight();
    await visit.tab.run(`{ const fill = document.querySelector(".mixer input"); fill.value = 0.5; fill.dispatchEvent(new Event("input", { bubbles: true })); }`);
    const after = await weight();
    expect(before !== after, `a more solid frame still weighs ${after}`);
    expect(await visit.tab.run<boolean>(`globalThis.kept.isConnected`), "the whole plan is made anew when one number changes");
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
    const service = await visit.tab.run<boolean>(`document.querySelector("#place").textContent.includes("service view") && document.querySelector("#zoom").disabled && document.querySelector("#open-map").disabled`);
    expect(service, "the service view has no nested chambers");
    for (let style = 0; style < 4; style++) {
      await visit.tab.run(`{ const styles = document.querySelector("#style"); styles.selectedIndex = ${style}; styles.dispatchEvent(new Event("change")); }`);
      await Bun.sleep(700);
    }
  });

  await check("the tour is as long as the start page says", { screen: SCREENS.phone }, async (visit) => {
    const said = await visit.tab.run<string>(`document.querySelector("#ready").textContent`);
    expect(said === `${minutes(timeline.duration / 1.5)}, with sound`, `it says "${said}"`);
  });

  await check("nothing is drawn while nothing moves", { screen: SCREENS.phone, before: COUNT_PICTURES }, async (visit) => {
    const drawn = async (seconds: number) => {
      const before = await visit.tab.run<number>(`globalThis.pictures`);
      await Bun.sleep(1000 * seconds);
      return (await visit.tab.run<number>(`globalThis.pictures`)) - before;
    };
    await Bun.sleep(3000);
    expect((await drawn(2)) === 0, "the start page keeps drawing");
    await visit.click("#start");
    await Bun.sleep(1000);
    expect((await drawn(1)) > 10, "the tour does not move");
    await visit.click("#play");
    await Bun.sleep(2500);
    expect((await drawn(2)) === 0, "the tour keeps drawing after it was stopped");
    const time = await visit.time();
    await visit.scheme(true);
    await Bun.sleep(600);
    expect((await drawn(0)) >= 0 && (await visit.time()) === time, "a new colour scheme moved the tour");
    await visit.click("#to-workshop");
    await Bun.sleep(500);
    expect((await drawn(1)) > 10, "the workshop does not move");
    await visit.click("#run");
    await Bun.sleep(4000);
    expect((await drawn(2)) === 0, "the workshop keeps drawing after it was stopped");
  });

  await check("a style chosen in free play stays there", { screen: SCREENS.desktop }, async (visit) => {
    await visit.goTo(45);
    const before = await atRest(visit);
    expect(Math.max(...before) - Math.min(...before) > 40, "the picture is blank while the tour stands still");
    await visit.click("#to-workshop");
    await visit.tab.run(`{ const styles = document.querySelector("#style"); styles.selectedIndex = 3; styles.dispatchEvent(new Event("change")); }`);
    await visit.settle();
    await visit.click(".aside-row [data-go=tour]");
    await visit.settle();
    const off = difference(before, await atRest(visit));
    expect(off < 1, `back in the tour, the picture differs by ${off}`);
  });

  await check("the tour can be read, and leads to its places", { screen: SCREENS.phone }, async (visit) => {
    await visit.click("#intro [data-transcript]");
    await visit.settle();
    const text = await visit.tab.run<string>(`document.querySelector("#transcript .page").textContent`);
    for (const { title, lines } of timeline.chapters) {
      expect(text.includes(title.replaceAll("'", "’")), `the chapter "${title}" is missing`);
      for (const { words } of lines) {
        const line = words.map(([word]) => word).join(" ").replaceAll("'", "’");
        expect(text.includes(line), `"${line}" is missing`);
      }
    }
    await visit.tab.run(`document.querySelectorAll("#transcript section button")[3].click()`);
    await visit.settle();
    expect((await visit.mode()) === "tour", "the times do not lead into the tour");
    const [time, start] = [await visit.time(), timeline.chapters[3]!.start];
    expect(Math.abs(time - start) <= 1, `the fourth chapter leads to ${time} s, not ${start} s`);
  });

  await check(
    "choices made while the picture is gone are kept",
    { screen: SCREENS.phone, before: KEEP_DEVICE },
    async (visit) => {
      await visit.goTo(0);
      await visit.click("#to-workshop");
      await visit.settle();
      await visit.tab.run(`globalThis.device.destroy(), globalThis.device = undefined`);
      await Bun.sleep(100);
      await visit.tab.run(`document.querySelectorAll("#products input")[1].click()`);
      await visit.tab.run(`document.querySelectorAll("#design input")[1].click()`);
      await visit.tab.until(`globalThis.device && !document.querySelector("#notice").firstChild`, 30);
      await visit.click("#open-plan");
      await visit.settle();
      const title = await visit.tab.run<string>(`document.querySelector("#plan .product").textContent`);
      expect(title.startsWith("Humanoid"), `the plan is for "${title}"`);
    },
  );

  await check(
    "if the picture does not come back, every part of the page says so, and one can try again",
    { screen: SCREENS.phone, before: KEEP_DEVICE },
    async (visit) => {
      await visit.goTo(0);
      await visit.click("#to-workshop");
      await visit.settle();
      await visit.tab.run(`globalThis.ask = GPU.prototype.requestAdapter; GPU.prototype.requestAdapter = async () => null; globalThis.device.destroy()`);
      await visit.tab.until(`document.querySelector("#notice button")`, 30);
      await visit.settle();
      expect((await visit.mode()) !== "workshop", "free play goes on without a picture");
      expect(await visit.tab.run<boolean>(`document.querySelector("#notice").checkVisibility() && document.querySelector("#canvas").inert`), "the notice is hidden, or the canvas can still be reached");
      await visit.tab.run(`GPU.prototype.requestAdapter = globalThis.ask`);
      await visit.click("#notice button");
      await visit.tab.until(`document.body.dataset.picture === "live"`, 30);
      await visit.settle();
      const picture = await thumbnail(visit);
      expect(Math.max(...picture) - Math.min(...picture) > 40, "the picture stays blank");
      visit.tab.errors.splice(0);
    },
  );

  await check(
    "the picture comes back after the system takes the graphics device",
    { screen: SCREENS.phone, before: KEEP_DEVICE },
    async (visit) => {
      await visit.goTo(45);
      await visit.tab.run(`globalThis.device.destroy(), globalThis.device = undefined`);
      await visit.tab.until(`globalThis.device`, 20);
      await visit.settle();
      const picture = await thumbnail(visit);
      expect(Math.max(...picture) - Math.min(...picture) > 40, "the picture stays blank");
    },
  );

  await check("the tour runs without its voice", { screen: SCREENS.phone, blocked: ["*narration*"] }, async (visit) => {
    await visit.click("#start");
    await Bun.sleep(4000);
    const time = await visit.time();
    // It runs at one and a half times the speed, and takes a moment to begin.
    expect(time >= 2 && time <= 7, `after four seconds the tour is at ${time} s`);
    visit.tab.errors.splice(0);
  });

  for (const [name, screen] of Object.entries(SCREENS)) {
    await check(`layout without WebGPU, ${name}`, { screen, before: NO_WEBGPU }, async (visit) => {
      for (const where of ["the start page", "the tour"]) {
        await visit.settle();
        const faults = [...(await visit.tab.run<string[]>(LAYOUT(screen))), ...(await visit.tab.run<string[]>(CONTRAST))];
        expect(!faults.length, `${where}: ${faults.join("; ")}`);
        await visit.goTo(20);
      }
    });
  }

  await check(
    "without WebGPU there are words, voice and a still picture",
    { screen: SCREENS.phone, before: NO_WEBGPU },
    async (visit) => {
      const text = await visit.tab.run<string>(`document.querySelector("#notice").innerText`);
      expect(/Safari 26.*Chrome/.test(text), `the notice reads "${text}"`);
      const hidden = `document.querySelector("#picture").getBoundingClientRect().bottom - document.querySelector("#" + document.body.dataset.mode).getBoundingClientRect().top`;
      await visit.settle();
      expect(Math.abs(await visit.tab.run<number>(hidden)) < 1, "the text covers the picture before the tour");
      await visit.click("#start");
      await Bun.sleep(3000);
      expect((await visit.time()) >= 2, "the tour does not run");
      expect(Math.abs(await visit.tab.run<number>(hidden)) < 1, "the text covers the picture during the tour");
      expect(!(await visit.tab.run<boolean>(`document.querySelector("#to-workshop").checkVisibility()`)), "free play is offered but cannot work");
      expect(await visit.tab.run<boolean>(`document.querySelector("#canvas").inert`), "the empty canvas can still be reached");
      await visit.click("#to-transcript");
      await visit.settle();
      expect(await visit.tab.run<boolean>(`document.querySelector("#transcript").checkVisibility({ visibilityProperty: true })`), "the tour cannot be read");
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

const NO_WEBGPU = `delete Navigator.prototype.gpu;`;

/** Counts the pictures that are drawn. */
const COUNT_PICTURES = `
globalThis.pictures = 0;
const next = GPUCanvasContext.prototype.getCurrentTexture;
GPUCanvasContext.prototype.getCurrentTexture = function () {
  globalThis.pictures += 1;
  return next.call(this);
};`;

/** Opens the test bench of an experiment from the list of what we do not know, and gives what one can do and read there. */
async function openBench(visit: Visit, id: string) {
  await visit.goTo(290);
  await visit.click("#open-truth");
  await visit.click("#truth [data-roadmap]");
  const experiment = `document.querySelector('#roadmap [data-experiment="${id}"]')`;
  await visit.tab.run(`{ const it = ${experiment}; it.open = true; it.querySelector("button:only-child").click(); }`);
  await visit.tab.until(`!!${experiment}.querySelector(".trial :is(canvas, .named)")`);
  const run = <T>(what: string) => visit.tab.run<T>(`${experiment}.${what}`);
  const texts = (what: string) => visit.tab.run<string[]>(`[...${experiment}.querySelectorAll(".trial ${what}")].map((it) => it.textContent)`);
  return {
    run,
    /** The figures below the pictures. */
    said: () => texts("dd"),
    /** What it says about the picture. */
    told: async () => (await texts("small")).join(" "),
    choose: (field: number, option: number) => run(`querySelectorAll(".trial fieldset")[${field}].querySelectorAll("input")[${option}].click()`),
    slide: (index: number, value: number) =>
      visit.tab.run(`{ const it = ${experiment}.querySelectorAll(".trial .named input")[${index}]; it.value = ${value}; it.dispatchEvent(new Event("input", { bubbles: true })); }`),
  };
}

/** The middle of the picture as it is on screen, at 32 × 32, as brightness. */
async function thumbnail({ tab }: Visit): Promise<number[]> {
  const [width, height] = await tab.run<[number, number]>(`[innerWidth, innerHeight]`);
  const clip = { x: 0, y: 0.2 * height, width, height: 0.3 * height, scale: 0.25 };
  const { data } = await tab.send("Page.captureScreenshot", { format: "png", clip });
  return tab.run(`(async () => {
    const small = new OffscreenCanvas(32, 32).getContext("2d");
    small.drawImage(await createImageBitmap(await (await fetch("data:image/png;base64,${data as string}")).blob()), 0, 0, 32, 32);
    return [...small.getImageData(0, 0, 32, 32).data].filter((_, index) => index % 4 === 1);
  })()`);
}

/** The picture once it no longer changes: what stands still is drawn once more, as finely as the device can. */
async function atRest(visit: Visit): Promise<number[]> {
  let last = await thumbnail(visit);
  for (let tries = 0; tries < 20; tries++) {
    await Bun.sleep(700);
    const next = await thumbnail(visit);
    if (difference(last, next) < 0.05) return next;
    last = next;
  }
  throw new Error("the picture does not come to rest");
}

function difference(a: number[], b: number[]): number {
  return a.reduce((sum, value, index) => sum + Math.abs(value - b[index]!), 0) / a.length;
}

function expect(condition: boolean, otherwise: string): asserts condition {
  if (!condition) throw new Error(otherwise);
}
