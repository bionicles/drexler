// How a short recording runs again and again.

/** Pictures a second, and seconds that a clip rests in the end. */
const PACE = 9;
const RESTS = 1.5;

/** Which picture of so many one sees after so many seconds: once through, a rest, and again. */
export function picture(seconds: number, count: number): number {
  const last = count - 1;
  return Math.min(last, (seconds % (last / PACE + RESTS)) * PACE);
}
