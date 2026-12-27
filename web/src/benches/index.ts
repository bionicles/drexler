// Which experiments one can try on the page.

import { load, type Facts } from "../engine";
import { joints } from "./joints";
import { shake } from "./shake";
import type { Tearing } from "./tearing";

/** Sets up the bench for an experiment. What it needs is only fetched when somebody asks for it. */
export const BENCHES: Record<string, (facts: Facts) => Promise<HTMLElement>> = {
  "stiffness-computed": async (facts) => shake(facts.aim),
  "joints-computed": async (facts) => joints(facts.samples, await load<Tearing>("joints")),
};
