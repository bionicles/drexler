// Bundles the page into dist/: one HTML file with its styles inside, one script, and the big files,
// each under a name that changes with its content, so any of them may be cached for ever.

import { mkdir, readdir, rm } from "node:fs/promises";

const here = import.meta.dir;
const dist = `${here}/dist`;

/** Style sheets, in the order they apply. */
const STYLES = ["base", "stage", "foot", "captions", "scrubber", "workshop", "sheets"];

/** The name of a file, with a mark that changes when its content does. */
function stamped(name: string, bytes: Uint8Array<ArrayBuffer>): string {
  const mark = Bun.hash(bytes).toString(36).slice(0, 8);
  const dot = name.lastIndexOf(".");
  return `${name.slice(0, dot)}.${mark}${name.slice(dot)}`;
}

async function read(path: string): Promise<Uint8Array<ArrayBuffer>> {
  return new Uint8Array(await Bun.file(`${here}/${path}`).arrayBuffer());
}

/** Writes a file into dist and returns what the page needs to fetch it. */
async function publish(name: string, bytes: Uint8Array<ArrayBuffer>): Promise<{ url: string; size: number }> {
  const url = stamped(name, bytes);
  await Bun.write(`${dist}/${url}`, bytes);
  return { url, size: bytes.length };
}

/** Files the host will not compress for us, so we do. */
const packed = async (name: string, path: string) =>
  publish(`${name}.bin`, Bun.gzipSync(await read(path), { level: 9 }));

/** What the page calls itself: its number, and the commit that it was built from, with a plus if files have changed since. */
async function version(): Promise<string> {
  const { version } = await Bun.file(`${here}/package.json`).json();
  const git = async (...words: string[]) => (await Bun.$`git ${words}`.cwd(here).nothrow().quiet().text()).trim();
  const changed = await git("status", "--porcelain", "--untracked-files=no");
  return `v${version} ${await git("rev-parse", "--short", "HEAD")}${changed ? "+" : ""}`;
}

async function styles(): Promise<string> {
  const sheets = await Promise.all(STYLES.map((name) => Bun.file(`${here}/src/styles/${name}.css`).text()));
  return sheets
    .join("\n")
    .replace(/\/\*[^]*?\*\//g, "")
    .replace(/\s+/g, " ")
    .replace(/ ?([{};,]) ?/g, "$1")
    .trim();
}

await rm(dist, { recursive: true, force: true });
await mkdir(dist);

const assets = {
  wasm: await packed("engine", "pkg/apm_web_bg.wasm"),
  library: await packed("library", "public/library.apm"),
  narration: await publish("narration.mp3", await read("public/narration.mp3")),
  joints: await packed("joints", "assets/bench/joints.json"),
  loading: await packed("loading", "assets/bench/loading.json"),
  landing: await packed("landing", "assets/bench/landing.json"),
  round: await packed("round", "assets/bench/round.json"),
  twice: await packed("twice", "assets/bench/twice.json"),
  leaving: await packed("leaving", "assets/bench/leaving.json"),
  zoo: await packed("zoo", "assets/bench/zoo.json"),
};
const posters = {
  light: await publish("poster-light.webp", await read("public/poster-light.webp")),
  dark: await publish("poster-dark.webp", await read("public/poster-dark.webp")),
};

const bundle = await Bun.build({
  entrypoints: [`${here}/src/main.ts`],
  target: "browser",
  minify: true,
  define: { ASSETS: JSON.stringify(assets), VERSION: JSON.stringify(await version()) },
});
if (!bundle.success || !bundle.outputs[0]) throw new AggregateError(bundle.logs, "the script did not build");
const script = await publish("page.js", new Uint8Array(await bundle.outputs[0].arrayBuffer()));

const css = await styles();
const html = (await Bun.file(`${here}/src/index.html`).text())
  .replace("/* styles */", () => css)
  .replace("page.js", script.url)
  .replace("poster-light.webp", posters.light.url)
  .replace("poster-dark.webp", posters.dark.url);
await Bun.write(`${dist}/index.html`, html);
// Other pages look for these under names that stay.
for (const name of ["preview.jpg", "preview.mp4"]) await Bun.write(`${dist}/${name}`, Bun.file(`${here}/public/${name}`));
// GitHub Pages would otherwise run the site through Jekyll.
await Bun.write(`${dist}/.nojekyll`, "");

const zipped = (text: string | Uint8Array) => `${(Bun.gzipSync(Buffer.from(text), {}).length / 1e3).toFixed(1)} kB zipped`;
const kilobytes = (bytes: number) => `${(bytes / 1e3).toFixed(1)} kB`;
console.log(`script   ${kilobytes(script.size)}, ${zipped(await Bun.file(`${dist}/${script.url}`).text())}`);
console.log(`styles   ${kilobytes(css.length)}, ${zipped(css)}`);
for (const [name, { size }] of Object.entries(assets)) console.log(`${name.padEnd(8)} ${kilobytes(size)}`);
console.log(`${(await readdir(dist)).length} files in ${dist}`);
