// Draws the still pictures shown where the moving one cannot run. Needs `cwebp`.

import { $ } from "bun";

const root = `${import.meta.dir}/..`;
for (const [name, dark] of [["light", 0], ["dark", 1]] as const) {
  const drawn = `${root}/out/poster-${name}.png`;
  await $`cargo run -q --release -p apm-tools --bin story -- t=64 size=1200x1200 covered=0.42 density=1.5 dark=${dark} out=${drawn}`.cwd(root);
  await $`cwebp -quiet -q 74 ${drawn} -o ${import.meta.dir}/public/poster-${name}.webp`;
}
