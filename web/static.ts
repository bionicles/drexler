// A small static file server with byte ranges, which browsers need for seeking in audio.

import type { Server } from "bun";

/** Serves dist/ under `base` on `port` (0: any free one). */
export function server(port: number, base: string): Server<undefined> {
  return Bun.serve({
    port,
    hostname: "localhost",
    async fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      if (!path.startsWith(base) || path.includes("..")) return new Response("Not here", { status: 404 });
      const file = Bun.file(`${import.meta.dir}/dist/${path.slice(base.length) || "index.html"}`);
      if (!(await file.exists())) return new Response("Not found", { status: 404 });
      return ranged(request, file);
    },
  });
}

function ranged(request: Request, file: ReturnType<typeof Bun.file>): Response {
  const headers = { "Accept-Ranges": "bytes", "Content-Type": file.type, "Cache-Control": "no-cache" };
  const range = /^bytes=(\d+)-(\d*)$/.exec(request.headers.get("Range") ?? "");
  if (!range) return new Response(file, { headers });
  const from = Number(range[1]);
  const to = Math.min(range[2] ? Number(range[2]) : Infinity, file.size - 1);
  return new Response(file.slice(from, to + 1), {
    status: 206,
    headers: { ...headers, "Content-Range": `bytes ${from}-${to}/${file.size}` },
  });
}
