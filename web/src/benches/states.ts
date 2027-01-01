// The round of a tool as states of a machine, each with what it takes to leave it, for the tools that we could make.

import type { Step } from "./round";
import type { State } from "./valleys";

/** How firmly a loaded tool holds its acetylene until the first taker comes, eV, by the best of three accurate methods (ωB97M-V, with
 * large basis sets; r2SCAN and PBE0 say 1.51 and 1.61): all that it gains by bonding, for it can let go one end at a time. In its deepest
 * state, the two atoms of germanium are bonded to each other, too. What is left behind is the empty tool with all its electrons paired. */
const HELD = 1.44;

/** By how much accurate methods put hills too low, on average over 76 reactions whose hills are known, eV: r2SCAN (arXiv:2008.03374), and PBE0
 * (arXiv:1203.5536, table IV). Where a method sees no hill, we add none. */
export const TOO_LOW = { r2scan: 0.31, pbe0: 0.16 };

/** What our tool may hold a molecule with. With an atom of silicon in place of the germanium that holds on to the pair the longest, it
 * is held more firmly (all three methods), and the hill of the second hydrogen changes by the learned force field, eV. That of the landing
 * hardly does, by r2SCAN: 0.51 against 0.54, with the tool not turned yet. */
export const TOOLS = [
  { name: "Two germanium", keeps: HELD, changes: {} },
  { name: "Germanium + silicon", keeps: HELD + 0.32, changes: { "The second hydrogen goes": 0.05 } },
] as const;

/** Whoever has missed one of these can try once more. It does no harm if it has not: the next try is at a fresh place, where a tool that is
 * done finds nothing to give and no room for what it has. */
const AGAIN = new Set(["The top of a block is closed"]);
/** A used taker meets three crystals of germanium one after the other, as in `CHANCES` in exhaust.rs. */
const CRYSTALS = 3;
const GIVES = new Set(["A taker gives its hydrogen away", "And the next one, too"]);

export interface Named {
  name: string;
  state: State;
}

/** All that has to go by itself in the mill, with `stays` seconds for each step, and the state in which tools wait. Hills are raised by what each
 * method misses on average, and of two methods, we take the one that says the higher pass then. `changes` says how much higher another tool's hills are. */
export function states(steps: Step[], stays: number, visits: number, wait: { keeps: number; waits: number }, changes: Record<string, number> = {}): Named[] {
  const alone = steps.filter(({ drives }) => !drives);
  const raised = (hill: number, by: number) => (hill > 0 ? hill + by : 0);
  const named = alone.map(({ name, climb, second, energy, wrong }) => ({
    name,
    state: { right: Math.max(raised(climb, TOO_LOW.r2scan), raised(second ?? 0, TOO_LOW.pbe0)) + (changes[name] ?? 0), falls: -energy.at(-1)!, stays, visits: GIVES.has(name) ? CRYSTALS : AGAIN.has(name) ? visits : 1, ...(wrong !== undefined && { wrong }) } as State,
  }));
  return [named[0]!, { name: "It keeps its molecule", state: wait }, ...named.slice(1)];
}
