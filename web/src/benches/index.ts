// Which experiments one can try on the page.

import { load, type Facts } from "../engine";
import { blade } from "./blade";
import { dirt } from "./dirt";
import { joints } from "./joints";
import { landing, type Landing } from "./landing";
import { leaving, type Hop } from "./leaving";
import { loading, type Part } from "./loading";
import { motor } from "./motor";
import { pocket } from "./pocket";
import { round, type Step } from "./round";
import { seal } from "./seal";
import { seat } from "./seat";
import { shake } from "./shake";
import { stack } from "./stack";
import type { Tearing } from "./tearing";

/** Sets up the bench for an experiment. What it needs is only fetched when somebody asks for it. */
export const BENCHES: Record<string, (facts: Facts) => Promise<HTMLElement>> = {
  "stiffness-computed": async (facts) => shake(facts.aim),
  "loading-computed": async (facts) => loading(facts, await load<Part[]>("loading")),
  "crystal-cycled": async (facts) => leaving(facts, await load<Hop[]>("leaving")),
  "layer-computed": async (facts) => round(facts, await load<Step[]>("round")),
  "seal-measured": async () => seal(),
  "carbon-on-diamond": async (facts) => landing(facts, await load<Landing>("landing")),
  "faces-split": async (facts) => blade(facts),
  "dirt-counted": async (facts) => dirt(facts),
  "stack-heated": async (facts) => stack(facts),
  "motor-tested": async (facts) => motor(facts),
  "pocket-measured": async (facts) => pocket(facts),
  "seating-measured": async (facts) => seat(facts),
  "joints-computed": async (facts) => joints(facts.samples, await load<Tearing>("joints")),
};
