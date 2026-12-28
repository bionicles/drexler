// What the twin of the line says, in words and as bars.

import type { Answer, Effort, Fault, Station } from "./engine";
import { percent } from "./format";

/** Ends of the bars, as powers of ten of cars a day. */
const BARS = [-1, 4] as const;

export const STATIONS: Record<Station, string> = {
  Gas: "Gas supply",
  Mills: "Mills",
  Cooling: "Cooling",
  Arms: "Arms",
};

/** How hard a change is. */
export const EFFORTS: Record<Effort, string> = {
  Drawing: "Easy: more of the same",
  Test: "Can be tested today",
  Research: "Needs research",
};

export const FAULTS: Record<Fault, string> = {
  Pipes: "Gas pipes are partly blocked",
  Mills: "Some mills stand still",
  Tools: "Worn tools make more mistakes",
  Water: "Too little water flows",
  Arms: "Arms are slow",
  Seals: "Gas leaks into the mills",
};

/** How far along a bar so many cars a day are, 0 to 1. */
export function along(cars: number): number {
  const [low, high] = BARS;
  return Math.min(1, Math.max(0, (Math.log10(Math.max(cars, 1e-9)) - low) / (high - low)));
}

/** What the twin concludes from the gauges, in words. */
export function verdict({ fault, clearer }: Answer["diagnosis"], isBroken: boolean): string {
  if (!fault) return isBroken ? "The twin sees nothing unusual. This fault is too small to tell from the errors of the gauges." : "The twin sees nothing unusual.";
  const [what, size] = fault;
  const sure = clearer > 10 ? "No other fault that it knows fits." : "But another fault would fit almost as well.";
  return `The twin says: ${FAULTS[what].toLowerCase()}, about ${percent(size)} of the worst. ${sure}`;
}

/** "Every 7 days", for a slider. */
export function every(days: number): string {
  return days === 1 ? "every day" : `every ${days} days`;
}
