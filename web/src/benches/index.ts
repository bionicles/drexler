// Which experiments one can try on the page.

import { load, type Facts } from "../engine";
import { joints } from "./joints";
import type { Tearing } from "./tearing";

/** Sets up the bench for an experiment. What it needs is only fetched when somebody asks for it. */
export const BENCHES: Record<string, (facts: Facts) => Promise<HTMLElement>> = {
  "joints-computed": async (facts) => joints(facts.samples, await load<Tearing>("joints")),
};
