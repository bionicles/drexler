// What the twin of the line says, in words and as bars.

import type { Answer, Day, Effort, Fault, Stack, Station } from "./engine";
import { length, percent, rounded } from "./format";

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

/** When something breaks on the day in the control room, in hours after midnight. */
export const BREAKS = 8;

/** Hours after midnight as a clock shows them: "8:15". */
export function clock(hours: number): string {
  const minutes = Math.round(hours * 60);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

/** How a day went on which something broke. */
export function story({ found, waited, missing }: Day): string {
  const noticed = found === null ? "The twin does not notice it." : `The twin knows by ${clock(found)} what is wrong.`;
  if (missing < 0.005) return `${noticed} The shelves bridge it, and no car is late.`;
  const late = `By midnight, ${rounded(missing)} ${missing > 1.5 ? "cars are" : "of a car is"} missing.`;
  if (waited === null) return `${noticed} ${late}`;
  return waited > BREAKS ? `${noticed} The shelves bridge it until ${clock(waited)}. ${late}` : `${noticed} Cars have to wait at once: full shelves do not help here. ${late}`;
}

/** What a car every thirty seconds takes. */
export function fullPace([asItIs, light]: Answer["full"]): string {
  const deep = ({ sheets, depth, heat, water }: Stack) =>
    `about ${rounded(sheets)} sheets of mills behind each other, ${length(depth)} deep. They give off ${rounded(heat / 1e9)} gigawatts of heat, and ${rounded(water[0])} cubic metres of water a second carry it away at ${rounded(water[1])} °C`;
  const none = "there is no room: the pipes for water and gas would fill the whole wall";
  const start = "The arms can do that already. The mills would have to keep up, day and night, with new blocks only.";
  const isLight = asItIs?.depth === light?.depth;
  const other = isLight ? "" : ` For one of 420 kilograms, ${light ? `it takes ${deep(light)}` : none}.`;
  return `${start} For this car, ${asItIs ? `that takes ${deep(asItIs)}` : none}.${other}`;
}
