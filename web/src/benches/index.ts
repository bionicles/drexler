// Which experiments one can try on the page.

import { make } from "../dom";
import { load, type Facts } from "../engine";
import { beginning } from "./beginning";
import { blade, FLAT_FACES, LATCHES } from "./blade";
import { chamber } from "./chamber";
import { controller } from "./controller";
import { dirt } from "./dirt";
import { inlet } from "./inlet";
import { joints } from "./joints";
import { landing, type Landing } from "./landing";
import { leaving, type Hop } from "./leaving";
import { loading, type Part } from "./loading";
import { mistakes } from "./mistakes";
import { motor } from "./motor";
import { CARBON_ON_SILICON, HYDROGEN_OFF_DIAMOND, places } from "./places";
import { pocket } from "./pocket";
import { posts } from "./posts";
import { rays } from "./rays";
import { round, type Step } from "./round";
import { twice, type Twice } from "./twice";
import { seal } from "./seal";
import { seat } from "./seat";
import { shake } from "./shake";
import { sides } from "./sides";
import { sleepers } from "./sleepers";
import { sliders } from "./sliders";
import { stack } from "./stack";
import type { Tearing } from "./tearing";

/** Sets up the bench for an experiment. What it needs is only fetched when somebody asks for it. */
export const BENCHES: Record<string, (facts: Facts) => Promise<HTMLElement>> = {
  "stiffness-computed": async (facts) => shake(facts.aim),
  "loading-computed": async (facts) => loading(facts, await load<Part[]>("loading")),
  "crystal-cycled": async (facts) => leaving(facts, await load<Hop[]>("leaving")),
  "layer-computed": async (facts) => round(facts, await load<Step[]>("round")),
  "rare-errors-computed": async (facts) => mistakes(facts),
  "sliding-marathon": async (facts) => sliders(facts),
  "joints-torn": async (facts) => blade(facts, LATCHES),
  "silicon-repeated": async () => places(CARBON_ON_SILICON),
  "hydrogen-off-diamond": async () => places(HYDROGEN_OFF_DIAMOND),
  "idle-tools-computed": async (facts) => sleepers(facts),
  "pocket-computed": async (facts) => inlet(facts),
  "one-chamber": async (facts) => chamber(facts),
  "grips-tested": async (facts) => posts(facts),
  "controller-designed": async (facts) => controller(facts),
  "gamma-aged": async (facts) => rays(facts),
  "seal-measured": async (facts) => seal(facts.seals),
  "carbon-on-diamond": async (facts) => landing(facts, await load<Landing>("landing")),
  "faces-split": async (facts) => blade(facts, FLAT_FACES),
  "dirt-counted": async (facts) => dirt(facts),
  "stack-heated": async (facts) => stack(facts),
  "motor-tested": async (facts) => motor(facts),
  "pocket-measured": async (facts) => pocket(facts),
  "seating-measured": async (facts) => seat(facts),
  "joints-computed": async (facts) => joints(facts.samples, await load<Tearing>("joints")),
};

/** What one can look at beside a claim, by its title. */
export const SIGHTS: Record<string, (facts: Facts) => Promise<HTMLElement>> = {
  "The very first layer": async () => beginning(),
  "Growing a whole block": async (facts) => make("div", {}, twice(facts, await load<Twice>("twice")), sides()),
};
