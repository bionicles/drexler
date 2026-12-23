// Serves dist/ the way a plain static host does: `bun serve.ts [port] [/sub/path/]`.

import { server } from "./static";

const { hostname, port } = server(Number(process.argv[2] ?? 8080), process.argv[3] ?? "/");
console.log(`http://${hostname}:${port}${process.argv[3] ?? "/"}`);
