// How fast the tour runs: a small menu, and what the viewer chose the last time.

import { make } from "./dom";

const SPEEDS = [1, 1.25, 1.5, 2, 3];
/** What it runs at until the viewer chooses. */
const USUAL = 1.25;
const KEPT = "speed";

/** Fills the menu, and tells `chosen` what it is set to, now and after every change. */
export function speedMenu(menu: HTMLSelectElement, chosen: (speed: number) => void): void {
  menu.append(...SPEEDS.map((speed) => make("option", { value: String(speed) }, `${speed}\u00d7`)));
  const last = Number(remembered());
  menu.value = String(SPEEDS.includes(last) ? last : USUAL);
  chosen(Number(menu.value));
  menu.addEventListener("change", () => {
    chosen(Number(menu.value));
    try {
      localStorage.setItem(KEPT, menu.value);
    } catch {
      // Some viewers do not let pages remember anything.
    }
  });
}

function remembered(): string | null {
  try {
    return localStorage.getItem(KEPT);
  } catch {
    return null;
  }
}
