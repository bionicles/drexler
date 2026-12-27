// Tests the built page in a real browser:
//
//   bun run.ts checks [only=roadmap]           does it work?
//   bun run.ts speed [card=weak] [pace=screen] [t=250,265] [size=phone]
//                                              how fast is it, perhaps on the weaker graphics card, or without haste?
//   bun run.ts shots [screens=phone,desktop] [scenes=intro,t90] [scheme=dark]
//
// Add `chrome=linux` or `chrome=windows` to choose the browser. Build the page first.

import { server } from "../../web/static";
import { openChrome, type Side } from "./chrome";
import { checks } from "./checks";
import { shots } from "./shots";
import { speed } from "./speed";

const [task = "checks", ...rest] = process.argv.slice(2);
const choice = Object.fromEntries(rest.map((argument) => argument.split("=") as [string, string]));
const BASE = "/drexler/";
const site = server(0, BASE);
const url = `http://localhost:${site.port}${BASE}`;
// Windows notices a new address inside WSL only after a moment.
await Bun.sleep(1500);

// To measure speed, let frames come as fast as they can be drawn.
const gentle = choice.pace === "screen";
const flags = task === "speed" && !gentle ? ["--disable-frame-rate-limit", "--disable-gpu-vsync"] : [];
if (choice.card === "weak") flags.push("--force_low_power_gpu");
const browser = openChrome(flags, choice.chrome as Side | undefined);
let failures = 0;
try {
  if (task === "checks") failures = await checks(browser, url, choice.only);
  else if (task === "speed") await speed(browser, url, gentle, choice.t?.split(",").map(Number), choice.size);
  else if (task === "shots") await shots(browser, url, choice.out ?? `${import.meta.dir}/../../out/e2e`, choice);
  else throw new Error(`no task named ${task}`);
} finally {
  await browser.close();
  site.stop(true);
}
process.exit(failures ? 1 : 0);
