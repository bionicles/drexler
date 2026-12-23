// Measures how many frames a second the page can draw, with nothing holding it back.

import type { Browser } from "./chrome";
import { SCREENS, Visit, type Screen } from "./visit";

const SIZES: Record<string, Screen> = {
  "phone 390×844 @3": SCREENS.phone,
  "desktop 1440×900 @1": SCREENS.desktop,
  "desktop 2560×1440 @1": { width: 2560, height: 1440, density: 1, touch: false },
  "desktop 1920×1080 @2": { width: 1920, height: 1080, density: 2, touch: false },
};
/** Where to start measuring, s: one moment for each kind of scene. Must be multiples of five. */
const MOMENTS = [10, 45, 90, 105, 125, 165, 180, 200, 215, 235];

/** Keeps the graphics device within reach, and notes how long each frame keeps the processor busy. */
const WATCH = `
const request = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (options) {
  return (globalThis.device = await request.call(this, options));
};
globalThis.busy = [];
const next = requestAnimationFrame;
globalThis.requestAnimationFrame = (frame) => next((now) => {
  const start = performance.now();
  frame(now);
  busy.push(performance.now() - start);
});`;

/** Counts frames for a few seconds, up to the moment the graphics card has finished the last of them. */
const MEASURE = `(async () => {
  await device.queue.onSubmittedWorkDone();
  busy.length = 0;
  const start = performance.now();
  await new Promise((done) => setTimeout(done, 3000));
  const frames = busy.length;
  await device.queue.onSubmittedWorkDone();
  const seconds = (performance.now() - start) / 1000;
  const times = busy.slice(0, frames).sort((a, b) => a - b);
  return { fps: frames / seconds, cpu: times[frames >> 1] };
})()`;

export async function speed(browser: Browser, url: string): Promise<void> {
  for (const [name, screen] of Object.entries(SIZES)) {
    const visit = await Visit.open(browser, url, { screen, before: WATCH });
    const { product } = (await visit.tab.send("Browser.getVersion")) as { product: string };
    const row: string[] = [];
    for (const moment of MOMENTS) {
      await visit.goTo(moment);
      // Gives the page time to find out how finely it can draw this.
      await Bun.sleep(3500);
      await visit.click("#play");
      await Bun.sleep(500);
      const { fps, cpu } = await visit.tab.run<{ fps: number; cpu: number }>(MEASURE);
      const scale = await visit.tab.run<string>(`performance.getEntriesByType("mark").at(-1).name`);
      row.push(`${String(moment).padStart(3)} s: ${fps.toFixed(0).padStart(4)} frames a second, processor ${cpu.toFixed(1)} ms a frame, ${scale}`);
    }
    const [canvas, card] = await visit.tab.run<[string, string]>(
      `[document.querySelector("#canvas").width + "×" + document.querySelector("#canvas").height,
        device.adapterInfo.vendor + " " + device.adapterInfo.architecture]`,
    );
    console.log(`${name}, canvas ${canvas}; ${product} on ${browser.name}, ${card}\n  ${row.join("\n  ")}`);
    await visit.close();
  }
}
