// Opens the page as a certain device, and works it the way a person would.

import { Tab } from "./cdp";
import type { Browser } from "./chrome";

/** A screen: size in CSS pixels, density, and the edges hidden by notches and home bars. */
export interface Screen {
  width: number;
  height: number;
  density: number;
  touch: boolean;
  safe?: { top: number; right: number; bottom: number; left: number };
}

export const SCREENS = {
  phone: { width: 390, height: 844, density: 3, touch: true, safe: { top: 59, right: 0, bottom: 34, left: 0 } },
  browser: { width: 390, height: 664, density: 3, touch: true },
  small: { width: 320, height: 568, density: 2, touch: true },
  landscape: { width: 844, height: 390, density: 3, touch: true, safe: { top: 0, right: 59, bottom: 21, left: 59 } },
  tablet: { width: 820, height: 1180, density: 2, touch: true },
  desktop: { width: 1440, height: 900, density: 1, touch: false },
} satisfies Record<string, Screen>;
export type ScreenName = keyof typeof SCREENS;

export interface Setting {
  screen: Screen;
  dark?: boolean;
  /** Requests to refuse, as URL patterns. */
  blocked?: string[];
  /** Run before the page's own script. */
  before?: string;
}

export class Visit {
  private constructor(readonly tab: Tab) {}

  static async open(browser: Browser, url: string, setting: Setting): Promise<Visit> {
    const { screen, dark = false, blocked = [], before = "" } = setting;
    const tab = await Tab.open(browser.wire);
    await tab.send("Emulation.setDeviceMetricsOverride", {
      width: screen.width,
      height: screen.height,
      deviceScaleFactor: screen.density,
      mobile: screen.touch,
    });
    await tab.send("Emulation.setTouchEmulationEnabled", { enabled: screen.touch, maxTouchPoints: 5 });
    if (screen.safe) await tab.send("Emulation.setSafeAreaInsetsOverride", { insets: screen.safe });
    await tab.send("Network.setBlockedURLs", { urls: blocked });
    await tab.send("Page.addScriptToEvaluateOnNewDocument", { source: before });
    const visit = new Visit(tab);
    await visit.scheme(dark);
    await tab.send("Page.navigate", { url });
    await tab.until(`document.querySelector("#start")?.disabled === false`, 90);
    return visit;
  }

  async scheme(dark: boolean): Promise<void> {
    await this.tab.send("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-color-scheme", value: dark ? "dark" : "light" }],
    });
  }

  async click(selector: string): Promise<void> {
    await this.tab.run(`document.querySelector(${JSON.stringify(selector)}).click()`);
  }

  async key(key: string, times = 1): Promise<void> {
    const code = key === " " ? "Space" : key;
    const text = key.length === 1 ? key : undefined;
    for (let i = 0; i < times; i++) {
      await this.tab.send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key, code, text, windowsVirtualKeyCode: KEYS[key] });
      await this.tab.send("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode: KEYS[key] });
    }
  }

  /** Drags the mouse or finger along a list of points, with either button. */
  async drag(points: [number, number][], pause = 20, button: "left" | "right" = "left"): Promise<void> {
    const held = button === "left" ? 1 : 2;
    const mouse = (type: string, [x, y]: [number, number]) =>
      this.tab.send("Input.dispatchMouseEvent", { type, x, y, button, buttons: type === "mouseReleased" ? 0 : held, clickCount: 1 });
    await mouse("mousePressed", points[0]!);
    for (const point of points.slice(1)) {
      await mouse("mouseMoved", point);
      await Bun.sleep(pause);
    }
    await mouse("mouseReleased", points.at(-1)!);
  }

  /** Taps twice. */
  async tapTwice(x: number, y: number): Promise<void> {
    for (let tap = 0; tap < 2; tap++) await this.drag([[x, y]], 0);
  }

  /** Enters the tour, stopped at `t`. Works by the keyboard, five seconds a step. */
  async goTo(t: number): Promise<void> {
    if ((await this.mode()) === "intro") await this.click("#start");
    if ((await this.time()) === undefined) throw new Error("the tour has no clock");
    await this.tab.run(`document.querySelector("#play[aria-label=Pause]")?.click()`);
    await this.tab.run(`document.querySelector("#scrubber").focus()`);
    await this.key("Home");
    await this.key("ArrowRight", Math.round(t / 5));
    await this.settle();
  }

  /** Lets movement finish. */
  async settle(): Promise<void> {
    await Bun.sleep(1300);
  }

  mode(): Promise<string> {
    return this.tab.run(`document.body.dataset.mode`);
  }

  /** Story time as the slider reports it, s. */
  async time(): Promise<number> {
    await this.tab.run(`new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))`);
    return Number(await this.tab.run(`document.querySelector("#scrubber").getAttribute("aria-valuenow")`));
  }

  close(): Promise<unknown> {
    return this.tab.send("Page.close");
  }
}

const KEYS: Record<string, number> = {
  " ": 32, PageUp: 33, PageDown: 34, End: 35, Home: 36, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Escape: 27, Tab: 9,
};
