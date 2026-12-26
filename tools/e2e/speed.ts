// Measures how many frames a second the page can draw, with nothing holding it back. Or, more gently, how long the
// graphics card needs for each frame at the pace of the screen.

import type { Browser } from "./chrome";
import { SCREENS, Visit, type Screen } from "./visit";

const SIZES: Record<string, Screen> = {
  "phone 390×844 @3": SCREENS.phone,
  "desktop 1440×900 @1": SCREENS.desktop,
  "desktop 2560×1440 @1": { width: 2560, height: 1440, density: 1, touch: false },
  "desktop 1920×1080 @2": { width: 1920, height: 1080, density: 2, touch: false },
};
/** Where to start measuring, s: one moment for each kind of scene. Must be multiples of five. */
const MOMENTS = [10, 45, 90, 100, 150, 185, 200, 240, 285, 320, 345, 375, 400, 425, 465, 530, 560, 600, 610, 640, 670, 690, 740];

/** Keeps the graphics device within reach, and notes how long each frame keeps the processor busy, and the card. */
const WATCH = `
const request = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (options) {
  return (globalThis.device = await request.call(this, options));
};
globalThis.busy = [];
globalThis.drawn = [];
const next = requestAnimationFrame;
globalThis.requestAnimationFrame = (frame) => next((now) => {
  const start = performance.now();
  frame(now);
  const sent = performance.now();
  busy.push(sent - start);
  globalThis.device?.queue.onSubmittedWorkDone().then(() => drawn.push(performance.now() - sent));
});`;

/** Counts frames for a `spell` of milliseconds, up to the moment the graphics card has finished the last of them. */
const measure = (spell: number) => `(async () => {
  await device.queue.onSubmittedWorkDone();
  busy.length = drawn.length = 0;
  const start = performance.now();
  await new Promise((done) => setTimeout(done, ${spell}));
  const frames = busy.length;
  await device.queue.onSubmittedWorkDone();
  const seconds = (performance.now() - start) / 1000;
  const [cpu, gpu] = [busy, drawn].map((times) => times.slice(0, frames).sort((a, b) => a - b)[frames >> 1]);
  return { fps: frames / seconds, cpu, gpu };
})()`;

/** If `gentle`, the browser must keep to the pace of the screen. Measures all sizes, or those with `named` in their name. */
export async function speed(browser: Browser, url: string, gentle: boolean, moments = MOMENTS, named = ""): Promise<void> {
  const sizes = Object.entries(SIZES).slice(0, gentle ? 2 : undefined).filter(([name]) => name.includes(named));
  for (const [name, screen] of sizes) {
    const visit = await Visit.open(browser, url, { screen, before: WATCH });
    const { product } = (await visit.tab.send("Browser.getVersion")) as { product: string };
    const row: string[] = [];
    for (const moment of moments) {
      await visit.goTo(moment);
      // Gives the page time to find out how finely it can draw this.
      await Bun.sleep(3500);
      await visit.click("#play");
      await Bun.sleep(500);
      const { fps, cpu, gpu } = await visit.tab.run<Record<"fps" | "cpu" | "gpu", number>>(measure(gentle ? 1000 : 3000));
      const scale = await visit.tab.run<string>(`performance.getEntriesByType("mark").at(-1).name`);
      row.push(`${String(moment).padStart(3)} s: ${fps.toFixed(0).padStart(4)} frames a second, processor ${cpu.toFixed(1)} ms a frame, ` +
        (gentle ? `card ${gpu.toFixed(1)} ms, ` : "") + scale);
    }
    const [canvas, card] = await visit.tab.run<[string, string]>(
      `[document.querySelector("#canvas").width + "×" + document.querySelector("#canvas").height,
        device.adapterInfo.vendor + " " + device.adapterInfo.architecture]`,
    );
    console.log(`${name}, canvas ${canvas}; ${product} on ${browser.name}, ${card}\n  ${row.join("\n  ")}`);
    await visit.close();
  }
}
