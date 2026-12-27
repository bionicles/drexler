// Films the tour, with its voice and captions: `bun film.ts [size=1280x720] [from=0] [to=305] [dark=0] [share=1]
// [copies=signal,chat] [out=../out/tour.mp4]`, or free play with `workshop=2`. The film itself is large. `copies` are
// smaller ones, see `COPIES`; `again=1` makes them from a film that is there already. Needs `ffmpeg`, or another one that
// the variable FFMPEG names, for example if yours cannot write AV1. Whatever the `film` tool does not know, it ignores.
//
// The film is made in parts of a minute. If it is stopped, the same command goes on where it was, unless anything that
// goes into the picture has changed since.

import { $ } from "bun";
import timeline from "../narration/timeline.json";
import init, { facts, programme } from "./pkg/apm_web.js";
import { type Page, pages } from "./src/captions";
import type { Facts, Line } from "./src/engine";
import { EVERYTHING, mentioned, parts, prices } from "./src/prices";
import { warming } from "./src/warming";

const root = `${import.meta.dir}/..`;
const args = new Map(process.argv.slice(2).map((arg) => arg.split("=", 2) as [string, string]));
const [width, height] = (args.get("size") ?? "1280x720").split("x").map(Number) as [number, number];
const [from, to] = [Number(args.get("from") ?? 0), Number(args.get("to") ?? timeline.duration)];
const fps = Number(args.get("fps") ?? 30);
const out = args.get("out") ?? `${root}/out/tour.mp4`;
const tall = height > width;
const below = args.has("workshop") ? 0 : tall ? 0.2 : 0.14;

/** The price list, while it is talked about: a sheet of paper with two columns, or one in tall pictures. */
async function priceList(time: (t: number) => string): Promise<string[]> {
  await init({ module_or_path: Bun.file(`${import.meta.dir}/pkg/apm_web_bg.wasm`).arrayBuffer() });
  const { experiments } = JSON.parse(facts()) as Facts;
  const { title, items, total } = prices(JSON.parse(programme(EVERYTHING, "[]")), experiments);
  const [begins, ends] = mentioned(timeline as unknown as Facts["timeline"]);
  const say = (style: string, layer: number, text: string, [from, to] = [begins, ends]) =>
    `Dialogue: ${layer},${time(from!)},${time(to!)},${style},,0,0,0,,{\\fad(400,300)}${text}`;
  const columns = tall ? 1 : 2;
  const rows = Math.ceil(items.length / columns);
  const [left, top, right] = [width * 0.03, height * 0.12, width * 0.97];
  const step = (height * (1 - below) * 0.97 - top) / (rows + 3.4);
  const wide = (right - left) / columns;
  const at = (x: number, y: number, side: 4 | 6) => `{\\an${side}\\pos(${Math.round(x)},${Math.round(y)})}`;
  const bottom = top + step * (rows + 3.4);
  const box = (x0: number, y0: number, x1: number, y1: number) =>
    `{\\pos(0,0)\\p1}m ${[x0, y0].map(Math.round).join(" ")} l ${[x1, y0, x1, y1, x0, y1].map(Math.round).join(" ")}`;
  const sheet = box(left, top, right, bottom);
  // A band behind what the narrator is talking about.
  const marks = parts(timeline as unknown as Facts["timeline"]).map(({ span, part }) => {
    const [x0, y0, x1, y1] =
      part === "total"
        ? [right - wide - step * 0.4, bottom - step * 1.4, right - step * 0.3, bottom - step * 0.2]
        : [left + step * 0.2, top + step * 1.7, left + wide - step * 0.3, top + step * (1.7 + part.first)];
    return say("Mark", 1, box(x0, y0, x1, y1), span);
  });
  const lines = items.flatMap(({ name, cost }, index) => {
    const x = left + wide * Math.floor(index / rows);
    const y = top + step * (2.2 + (index % rows));
    return [
      say("Quiet", 2, at(x + step * 1.1, y, 6) + (index + 1)),
      say("Item", 2, at(x + step * 1.4, y, 4) + name),
      say("Item", 2, at(x + wide - step * 0.6, y, 6) + cost),
    ];
  });
  const heading = say("Head", 2, at(left + step * 0.6, top + step, 4) + title);
  const sum = say("Head", 2, at(right - step * 0.6, bottom - step * 0.8, 6) + total);
  return [say("Sheet", 0, sheet), ...marks, heading, ...lines, sum];
}

/** The two estimates of heat, while they are compared: a small card at the right. */
async function warmingCard(time: (t: number) => string): Promise<string[]> {
  await init({ module_or_path: Bun.file(`${import.meta.dir}/pkg/apm_web_bg.wasm`).arrayBuffer() });
  const { title, estimates, shown } = warming(JSON.parse(facts()) as Facts);
  const step = tall ? width * 0.07 : height * 0.075;
  const wide = step * 7.2;
  const [left, top] = [width * 0.97 - wide, height * 0.12];
  const say = (style: string, layer: number, text: string, [from, to] = shown) =>
    `Dialogue: ${layer},${time(from)},${time(to)},${style},,0,0,0,,{\\fad(300,300)}${text}`;
  const box = (y: number, rows: number, inset = 0) => {
    const [x0, y0, x1, y1] = [left + inset, y, left + wide - inset, y + rows * step].map(Math.round);
    return `{\\pos(0,0)\\p1}m ${x0} ${y0} l ${x1} ${y0} ${x1} ${y1} ${x0} ${y1}`;
  };
  const at = (x: number, y: number, side: 4 | 6) => `{\\an${side}\\pos(${Math.round(x)},${Math.round(y)})}`;
  const large = `{\\fs${Math.round(step * 0.62)}}`;
  const rows = estimates.flatMap(({ name, warmer, told }, index) => {
    const y = top + step * (index + 1);
    return [
      say("Mark", 1, box(y, 0.9, step * 0.15), told),
      say("Item", 2, `${at(left + step * 0.4, y + step * 0.45, 4)}{\\fs${Math.round(step * 0.42)}}${name}`),
      say("Head", 2, at(left + wide - step * 0.4, y + step * 0.45, 6) + large + warmer),
    ];
  });
  return [
    say("Sheet", 0, box(top, estimates.length + 1.1)),
    say("Head", 2, `${at(left + step * 0.4, top + step * 0.52, 4)}{\\fs${Math.round(step * 0.42)}}${title}`),
    ...rows,
  ];
}

/** What the colours mean, in the corner below the clock, while there is something to explain. */
async function colourKeys(time: (t: number) => string): Promise<string[]> {
  await init({ module_or_path: Bun.file(`${import.meta.dir}/pkg/apm_web_bg.wasm`).arrayBuffer() });
  const { keys, paints } = JSON.parse(facts()) as Facts;
  const step = tall ? width * 0.04 : height * 0.04;
  const [left, top, side] = [height * 0.02, height * 0.065, step * 0.6];
  const fill = (name: string) => {
    const { light, dark } = paints.find((paint) => paint.name === name)!;
    const rgb = args.get("dark") === "1" ? dark : light;
    return `&H${rgb.slice(5)}${rgb.slice(3, 5)}${rgb.slice(1, 3)}&`;
  };
  return keys.flatMap(({ span: [begins, ends], meanings }) =>
    meanings.flatMap(([paint, meaning], row) => {
      const y = Math.round(top + (row + 0.5) * step);
      const say = (text: string) =>
        `Dialogue: 1,${time(begins)},${time(ends)},Key,,0,0,0,,{\\fad(400,300)}${text}`;
      const box = `m 0 0 l ${[side, 0, side, side, 0, side].map(Math.round).join(" ")}`;
      return [
        say(`{\\an4\\pos(${Math.round(left)},${y})\\1c${fill(paint)}\\p1}${box}`),
        say(`{\\an4\\pos(${Math.round(left + side * 1.5)},${y})}${meaning[0]!.toUpperCase()}${meaning.slice(1)}`),
      ];
    }),
  );
}

/** Colours of what is written over the picture: letters, letters that wait, and what surrounds them. */
const [ink, pale, paper] = args.get("dark") === "1" ? ["ECE5D9", "8C8A88", "1D2024"] : ["2B2F36", "9A978F", "F1EADC"];

/** Captions in the Advanced SubStation format. Words are pale until they are spoken. */
async function subtitles(): Promise<string> {
  const letter = Math.round(tall ? width * 0.052 : height * 0.04);
  const small = tall ? width * 0.019 : height * 0.0222;
  // Colours are written blue first.
  const colour = (rgb: string) => `&H00${rgb.slice(4)}${rgb.slice(2, 4)}${rgb.slice(0, 2)}`;
  const time = (t: number) => new Date(Math.max(0, t) * 1000).toISOString().slice(12, 22);
  const shown = (timeline.chapters.flatMap((chapter) => chapter.lines) as unknown as Line[]).flatMap(pages);
  const event = (page: Page, index: number) => {
    const start = page[0]![1] - 0.25;
    const end = Math.min(page.at(-1)![2] + 1.2, (shown[index + 1]?.[0]?.[1] ?? Infinity) - 0.25);
    const words = page.map(([text, begins], i) => {
      const next = page[i + 1]?.[1] ?? begins;
      const wait = i ? "" : `{\\k${Math.round((begins - start) * 100)}}`;
      return `${wait}{\\k${Math.max(1, Math.round((next - begins) * 100))}}${text}`;
    });
    return `Dialogue: 0,${time(start)},${time(end)},Said,,0,0,0,,${words.join(" ")}`;
  };
  const visible = shown.filter((page) => page.at(-1)![2] > from && page[0]![1] < to);
  return `[Script Info]
ScriptType: v4.00+
PlayResX: ${width}
PlayResY: ${height}
WrapStyle: 0

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV
Style: Said,DejaVu Serif,${letter},${colour(ink)},${colour(pale)},${colour(paper)},${colour(paper)},0,1,${letter * 0.14},0,2,${width * 0.08},${width * 0.08},${Math.round(height * below * 0.3)}
Style: Sheet,DejaVu Sans,20,&H10${colour(paper).slice(4)},&H00000000,${colour(pale)},&H00000000,0,1,1.5,0,7,0,0,0
Style: Mark,DejaVu Sans,20,&H60${colour(ink === "2B2F36" ? "E8B04A" : "8A6420").slice(4)},&H00000000,&H00000000,&H00000000,0,1,0,0,7,0,0,0
Style: Head,DejaVu Serif,${small * 1.25},${colour(ink)},${colour(ink)},${colour(paper)},&H00000000,0,1,0,0,7,0,0,0
Style: Item,DejaVu Sans,${small},${colour(ink)},${colour(ink)},${colour(paper)},&H00000000,0,1,0,0,7,0,0,0
Style: Key,DejaVu Sans,${small * 1.1},${colour(ink)},${colour(ink)},${colour(paper)},&H00000000,0,1,${small * 0.12},0,7,0,0,0
Style: Quiet,DejaVu Sans,${small},${colour(pale)},${colour(pale)},${colour(paper)},&H00000000,0,1,0,0,7,0,0,0

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
${[...(await priceList(time)), ...(await warmingCard(time)), ...(await colourKeys(time)), ...visible.map((page) => event(page, shown.indexOf(page)))].join("\n")}
`;
}

const captions = `${root}/out/captions.ass`;
await Bun.write(captions, await subtitles());
await $`cargo build -q --release -p apm-tools --bin film`.cwd(root);

// What changes the picture, and what else the tool has to know.
const looks = [...args].filter(([key]) => !["out", "from", "to", "share", "copies", "again"].includes(key)).map(([key, value]) => `${key}=${value}`);
const passed = [...looks, `share=${args.get("share") ?? 1}`];
// The clock in the corner makes it easy to say which moment one means.
const clock =
  `drawtext=font=DejaVu Sans Mono:text='%{pts\\:gmtime\\:0\\:%M\\\\\\:%S}'` +
  `:x=h*0.02:y=h*0.02:fontsize=h*0.028:fontcolor=0x${ink}:borderw=${Math.ceil(height * 0.0035)}:bordercolor=0x${paper}`;
const picture = ["-f", "rawvideo", "-pix_fmt", "rgb24", "-s", `${width}x${height}`, "-r", `${fps}`, "-i", "-"];
// Free play has nothing to say.
const silent = args.has("workshop");
const voice = silent ? [] : ["-ss", `${from}`, "-t", `${to - from}`, "-i", `${import.meta.dir}/public/narration.mp3`];
// Without these, players guess how colours are stored, and guess wrong.
const hd = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"];
const video = ["-c:v", "libx264", "-crf", args.get("crf") ?? "16", "-pix_fmt", "yuv420p", "-threads", "6", ...hd];
const sound = ["-c:a", "aac", "-b:a", "160k"];
const ffmpeg = process.env.FFMPEG ?? "ffmpeg";
/** Films from one moment to another, without the voice. */
async function part(begins: number, ends: number, file: string) {
  // Captions and clock go by the time of the whole film.
  const written = `setpts=PTS+${begins}/TB,${silent ? "" : `ass=${captions},`}${clock},setpts=PTS-STARTPTS`;
  const filters = `scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,${written}`;
  const span = [`from=${begins}`, `to=${ends}`];
  await $`${root}/target/release/film ${passed} ${span} below=${below} 2> /dev/null | ffmpeg -v error -y ${picture} -vf ${filters} ${video} ${file}.new.mp4`.cwd(
    root,
  );
  if (!Bun.file(`${file}.new.mp4`).size) throw new Error(`${file} is empty`);
  await $`mv ${file}.new.mp4 ${file}`;
}

if (args.get("again") !== "1") {
  const all = new Bun.CryptoHasher("sha256");
  for (const file of [`${root}/target/release/film`, `${root}/web/public/library.apm`, captions]) {
    all.update(await Bun.file(file).arrayBuffer());
  }
  const parts = `${root}/out/parts/${all.update([...looks, clock, ...video].join()).digest("hex").slice(0, 16)}`;
  await $`mkdir -p ${parts}`;
  // Free play only runs on, from one picture to the next.
  const long = silent ? to - from : 60;
  const files = [];
  for (let begins = from; begins < to - 0.5 / fps; begins += long) {
    const ends = Math.min(begins + long, to);
    const file = `${parts}/${begins.toFixed(2)}-${ends.toFixed(2)}.mp4`;
    if (!(await Bun.file(file).exists())) await part(begins, ends, file);
    files.push(file);
    console.log(`filmed ${begins}–${ends.toFixed(1)} s`);
  }
  await Bun.write(`${parts}/list`, files.map((file) => `file '${file}'\n`).join(""));
  const joined = ["-f", "concat", "-safe", "0", "-i", `${parts}/list`];
  await $`ffmpeg -v error -y ${joined} ${voice} -c:v copy ${sound} -movflags +faststart -shortest ${out}`;
  await $`rm -r ${root}/out/parts`;
}
const megabytes = (file: string) => Bun.file(file).size / 1e6;
if (!megabytes(out)) throw new Error(`${out} is empty`);
console.log(`wrote ${out}, ${megabytes(out).toFixed(1)} MB`);

type Copy = { fits: number; codec: string[]; high: number };
/** Copies for places that take no large files: how many megabytes each may have, how it is coded, and lines of picture. */
const COPIES: Record<string, Copy> = {
  // Signal takes 100 MB. H.264 plays on every device. At this size, fewer lines look better than more: 720 score 68 of 100
  // (VMAF) in the oven, and 1080 score 56.
  signal: { fits: 99.99, codec: ["libx264", "-preset", "veryslow", "-tune", "animation"], high: 720 },
  // AV1 needs about half as many bits for the same picture. It is still too little for the gas in the oven, at any size. Above
  // 720 lines, a film of twelve minutes does not fit.
  chat: { fits: 31, codec: ["libsvtav1", "-preset", "6"], high: 720 },
};

for (const name of args.get("copies")?.split(",") ?? []) {
  const { fits, codec, high } = COPIES[name]!;
  const copy = out.replace(/\.mp4$/, `-${name}.mp4`);
  const voices = silent ? 0 : 96;
  let lines = Math.min(high, height);
  let before = Infinity;
  // In two passes, so that still moments leave room for busy ones. They do not hit the size exactly, so aim again by as much
  // as they missed it. If that hardly helps, the picture is as coarse as it can get, and needs fewer lines.
  for (let share = 0.985; share > 0.5; ) {
    const rate = Math.floor((fits * share * 8000) / (to - from) - voices);
    const small = ["-i", out, "-vf", `scale=-2:${lines}:flags=lanczos`, "-c:v", ...codec, "-b:v", `${rate}k`, "-g", "300"];
    const both = ["-v", "error", "-y", ...small, "-pix_fmt", "yuv420p", "-passlogfile", `${copy}.log`, ...hd];
    await $`nice -n 19 ${ffmpeg} ${both} -pass 1 -an -f null /dev/null`;
    await $`nice -n 19 ${ffmpeg} ${both} -pass 2 -c:a aac -b:a ${voices || 96}k -movflags +faststart ${copy}`;
    if (megabytes(copy) <= fits) break;
    if (megabytes(copy) > 0.97 * before) lines = 2 * Math.round(0.4 * lines);
    else share *= (0.99 * fits) / megabytes(copy);
    before = megabytes(copy);
  }
  await $`rm -f ${copy}.log-0.log ${copy}.log-0.log.mbtree`;
  console.log(`wrote ${copy}, ${megabytes(copy).toFixed(1)} MB`);
}
