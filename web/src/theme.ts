// Light or dark, always as the system says. The page follows in CSS; this tells the picture.

import { calm } from "./calm";
import { clamp } from "./ease";

/** Time a change takes, s. Matches --change in base.css. */
const CHANGE = 0.3;

export class Theme {
  private readonly dark = matchMedia("(prefers-color-scheme: dark)");
  /** 0 light, 1 dark. */
  private level = Number(this.dark.matches);

  /** `changed` hears when the system changes its mind. */
  constructor(changed: () => void) {
    this.dark.addEventListener("change", changed);
  }

  tick(dt: number): number {
    const target = Number(this.dark.matches);
    const step = calm.matches ? 1 : dt / CHANGE;
    this.level += clamp(target - this.level, -step, step);
    return this.level * this.level * (3 - 2 * this.level);
  }
}
