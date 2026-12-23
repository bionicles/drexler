// The part of the tester that runs beside the browser, under Node, perhaps on the Windows side.
// It starts a private, windowless Chrome and joins its debugging pipe to our own input and output.

export const LAUNCH = String.raw`
const { spawn } = require("child_process");
const { mkdtempSync, rmSync } = require("fs");
const { join } = require("path");
const [chrome, ...flags] = process.argv.slice(1);
const profile = mkdtempSync(join(require("os").tmpdir(), "drexler-e2e-"));
const browser = spawn(chrome, ["--user-data-dir=" + profile, ...flags], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] });
process.stdin.pipe(browser.stdio[3]);
browser.stdio[4].pipe(process.stdout);
process.stdin.on("end", () => browser.kill());
browser.on("exit", () => {
  rmSync(profile, { recursive: true, force: true, maxRetries: 20, retryDelay: 200 });
  process.exit();
});
`;
