// The round of a tool as states of a machine, each with what it takes to leave it, for the tools that we could make.

import type { Step } from "./round";
import type { State } from "./valleys";

/** How firmly a loaded tool holds its acetylene until the first taker comes, eV, by the best of three accurate methods (ωB97M-V, with
 * large basis sets; r2SCAN and PBE0 say 1.59 and 1.69): all that it gains by bonding, for it can let go one end at a time. In its deepest
 * state, the two atoms of germanium are bonded to each other, too. */
const HELD = 1.52;

/** What our tool may hold a molecule with. With an atom of silicon in place of the germanium that holds on to the pair the longest, it
 * is held more firmly (all three methods), and the hill of the second hydrogen changes by the learned force field, eV. That of the landing
 * hardly does, by r2SCAN: 0.51 against 0.54. */
export const TOOLS = [
  { name: "Two of germanium", keeps: HELD, changes: {} },
  { name: "One of silicon", keeps: HELD + 0.32, changes: { "The second hydrogen goes": 0.05 } },
] as const;

/** How far the tool goes down before the first bond to the diamond. The hill of that bond, by r2SCAN with def2-SVP, eV: 0.54 and 0.25, each
 * from the lowest state that we know there. With the lower tool, the highest picture is one on a way that a learned force field found, and
 * the rest of the landing has not been calculated from there. */
export const DEPTHS = [
  { name: "As in our pictures", changes: {} },
  { name: "0.08 nanometres lower", changes: { "The pair is laid": -0.29 } },
] as const;

/** Hills that several choices change. */
export function together(...choices: Record<string, number>[]): Record<string, number> {
  const all: Record<string, number> = {};
  for (const [name, more] of choices.flatMap(Object.entries)) all[name] = (all[name] ?? 0) + more;
  return all;
}

/** Whoever has missed one of these can try once more. It does no harm if it has not: the next try is at a fresh place, where a tool that is
 * done finds nothing to give and no room for what it has. */
const AGAIN = new Set(["It is loaded", "A taker gives its hydrogen away", "And the next one, too", "The top of a block is closed"]);

export interface Named {
  name: string;
  state: State;
}

/** All that has to go by itself in the mill, with `stays` seconds for each step, and the state in which tools wait. Of two methods, we
 * take the one that says the higher pass. `changes` says how much higher another tool's hills are. */
export function states(steps: Step[], stays: number, visits: number, wait: { keeps: number; waits: number }, changes: Record<string, number> = {}): Named[] {
  const alone = steps.filter(({ drives }) => !drives);
  const named = alone.map(({ name, climb, second, energy, wrong }) => ({
    name,
    state: { right: Math.max(climb, second ?? 0) + (changes[name] ?? 0), falls: -energy.at(-1)!, stays, visits: AGAIN.has(name) ? visits : 1, ...(wrong !== undefined && { wrong }) } as State,
  }));
  return [named[0]!, { name: "It keeps its molecule", state: wait }, ...named.slice(1)];
}
