// Starts the moving picture, starts it again when the system has taken the graphics device away, as phones do, and shows a
// still one where it cannot run. The page has its voice, captions and notes without it.

import { find } from "./dom";
import { Engine } from "./engine";
import { notify } from "./notice";
import { Still } from "./still";

/** How often to see whether the device is still there while nothing is drawn, ms. */
const LOOK = 1000;

/** Reasons that trying again will not change. */
const HOPELESS: Record<string, string> = {
  "not secure": "The moving picture needs a secure address, one that starts with https.",
  "no WebGPU":
    "The moving picture needs WebGPU, which this browser does not have. Safari 26 or newer has it, and so do recent versions of Chrome, Edge and Firefox.",
};

export class Picture {
  /** True where only the still picture can be shown. */
  isStill = false;
  private engine: Engine | undefined;
  private readonly still: Still;

  /**
   * `progress` hears how much has arrived, 0 to 1. `changed` gets each new engine, or nothing when the last one is gone or
   * could not start.
   */
  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly progress: (share: number) => void,
    private readonly changed: (engine: Engine | undefined) => void,
  ) {
    this.still = new Still(find("#picture"), canvas, [...document.querySelectorAll<HTMLElement>(".foot")]);
    setInterval(() => this.live(), LOOK);
  }

  async start(): Promise<void> {
    try {
      if (!("gpu" in navigator)) throw new Error(isSecureContext ? "no WebGPU" : "not secure");
      this.engine = await Engine.start(this.canvas, this.progress);
      this.isStill = false;
      this.still.hide();
      notify();
    } catch (reason) {
      console.warn("There is no moving picture:", reason);
      this.isStill = true;
      this.still.show();
      const hopeless = HOPELESS[reason instanceof Error ? reason.message : ""];
      const words = "You can still listen and read along.";
      if (hopeless) notify(`${hopeless} ${words}`);
      else notify(`The moving picture could not start on this device. ${words}`, () => void this.again());
    }
    this.changed(this.engine);
  }

  /** The engine, if it can draw. One whose device is gone is given up, and another one started. */
  live(): Engine | undefined {
    const { engine } = this;
    if (!engine?.lost) return engine;
    this.engine = undefined;
    this.changed(undefined);
    engine.app.free();
    void this.again();
    return undefined;
  }

  private again(): Promise<void> {
    notify("One moment: the picture is starting again.");
    return this.start();
  }
}
