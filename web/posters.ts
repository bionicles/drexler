// Draws the still pictures shown where the moving one cannot run, and what other pages show of a link to this one. Needs `cwebp`
// and `ffmpeg`.

import { $ } from "bun";
import timeline from "../narration/timeline.json";

const root = `${import.meta.dir}/..`;
for (const [name, dark] of [["light", 0], ["dark", 1]] as const) {
  const drawn = `${root}/out/poster-${name}.png`;
  await $`cargo run -q --release -p apm-tools --bin story -- t=67 size=1200x1200 covered=0.42 density=1.5 dark=${dark} out=${drawn}`.cwd(root);
  await $`cwebp -quiet -q 74 ${drawn} -o ${import.meta.dir}/public/poster-${name}.webp`;
}

// A tool lays two carbon atoms and leaves, while the narrator speaks this line. The press and the first lift, at about twice tour speed.
const laying = timeline.chapters.flatMap((chapter) => chapter.lines).find((line) => line.id === "order")!;
const within = (share: number) => laying.start + share * (laying.end - laying.start);
const size = "1200x630";
const [from, to, seconds, fps] = [within(0.225), within(0.426), 4, 24];
const clip = `film -- size=${size} dark=1 share=0.4 from=${from} to=${to} fps=${(fps * seconds) / (to - from)}`.split(" ");
await $`cargo run -q --release -p apm-tools --bin ${clip} | ffmpeg -v error -y -f rawvideo -pix_fmt rgb24 -s ${size} -framerate ${fps} -i - -c:v libx264 -preset veryslow -crf 26 -pix_fmt yuv420p -movflags +faststart -an ${import.meta.dir}/public/preview.mp4`.cwd(root);
const still = `${root}/out/preview.png`;
await $`cargo run -q --release -p apm-tools --bin story -- t=${within(0.302)} columns=1 size=${size} dark=1 out=${still}`.cwd(root);
await $`ffmpeg -v error -y -i ${still} -q:v 3 ${import.meta.dir}/public/preview.jpg`;
