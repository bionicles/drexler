// Starts a private Chrome and connects to it. Windows Chrome draws on the real graphics card. Linux
// Chrome under WSL has no usable WebGPU driver: the page runs there, but its picture stays blank, so
// it can test the controls and nothing that is drawn.

import { existsSync } from "node:fs";
import { LAUNCH } from "./launch";
import type { Wire } from "./cdp";

export interface Browser {
  name: string;
  wire: Wire;
  close(): Promise<void>;
}

const SIDES = {
  windows: {
    node: "/mnt/c/Program Files/nodejs/node.exe",
    chrome: "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    // Without the first, Chrome started by an administrator restarts itself and leaves our pipe behind.
    flags: ["--do-not-de-elevate"],
  },
  linux: {
    node: "node",
    chrome: "/usr/bin/google-chrome",
    flags: ["--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-webgpu-adapter=swiftshader"],
  },
};
export type Side = keyof typeof SIDES;

const FLAGS = [
  "--headless=new",
  "--remote-debugging-pipe",
  "--no-first-run",
  "--no-default-browser-check",
  "--disable-extensions",
  "--mute-audio",
];

/** `extra` are more command-line flags for Chrome. */
export function openChrome(extra: string[] = [], wanted?: Side): Browser {
  const name = wanted ?? (existsSync(SIDES.windows.node) ? "windows" : "linux");
  const { node, chrome, flags } = SIDES[name];
  const child = Bun.spawn([node, "-e", LAUNCH, chrome, ...FLAGS, ...flags, ...extra], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: "inherit",
  });
  const listeners: ((message: string) => void)[] = [];
  void listen(child.stdout, (message) => listeners.forEach((listener) => listener(message)));
  const wire: Wire = {
    send(message) {
      child.stdin.write(`${message}\0`);
      child.stdin.flush();
    },
    receive: (listener) => void listeners.push(listener),
  };
  return {
    name,
    wire,
    async close() {
      wire.send(JSON.stringify({ id: 0, method: "Browser.close" }));
      await child.exited;
    },
  };
}

/** Messages end with a zero byte. */
async function listen(output: ReadableStream<Uint8Array>, listener: (message: string) => void): Promise<void> {
  const decoder = new TextDecoder();
  const reader = output.getReader();
  let parts: string[] = [];
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return;
    const [first, ...rest] = decoder.decode(value, { stream: true }).split("\0");
    parts.push(first!);
    for (const next of rest) {
      listener(parts.join(""));
      parts = [next];
    }
  }
}
