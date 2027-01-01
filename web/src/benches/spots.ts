// Dust that falls by chance: the sums behind the test bench for dirt.

/** At most so many specks are worth drawing on one joint. */
const MOST = 40;

/** The share of joints on which nothing lands, if so many specks fall on one on average: Poisson's law. */
export function clean(falls: number): number {
  return Math.exp(-falls);
}

/** How often a joint has to be closed on average until nothing lies in it. */
export function tries(falls: number): number {
  return Math.exp(falls);
}

/** Where specks lie on one joint, 0–1 in both directions. The same `name` always gives the same ones. */
export function landed(falls: number, name: string): [number, number][] {
  const next = chance(name);
  // Specks fall one after the other, until the time is over.
  const specks: [number, number][] = [];
  for (let time = -Math.log(1 - next()); time < falls && specks.length < MOST; time -= Math.log(1 - next())) specks.push([next(), next()]);
  return specks;
}

/** Only dirty joints reopen. A clean joint stays closed. */
export function remaining(falls: number, name: string, retries: number): [number, number][] {
  let specks = landed(falls, `${name}/0`);
  for (let k = 1; k <= retries && specks.length; k++) specks = landed(falls, `${name}/${k}`);
  return specks;
}

/** Numbers between 0 and 1 without any order, but the same for the same name. */
function chance(name: string): () => number {
  let state = number(name);
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32;
  };
}

/** A number for a name. */
function number(name: string): number {
  let sum = 0x811c9dc5;
  for (const letter of name) sum = Math.imul(sum ^ letter.codePointAt(0)!, 0x01000193);
  return sum;
}
