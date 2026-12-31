// What a hundred tries prove: the sums behind the test benches for single atoms.

/** The chance that at least `needed` of so many tries succeed, if each does with this chance. */
export function passes(chance: number, tries: number, needed: number): number {
  if (chance >= 1) return 1;
  if (chance <= 0) return needed ? 0 : 1;
  let [term, sum] = [tries * Math.log(1 - chance), 0];
  for (let hits = 0; hits <= tries; hits++) {
    if (hits >= needed) sum += Math.exp(term);
    term += Math.log((tries - hits) / (hits + 1)) + Math.log(chance / (1 - chance));
  }
  return Math.min(1, sum);
}

/** Between which bounds the true chance lies, as sure as 19 times out of 20, if so many tries had so many hits (Wilson 1927). */
export function between95(hits: number, tries: number): [least: number, most: number] {
  if (!tries) return [0, 1];
  const [z, share] = [1.96, hits / tries];
  const middle = (share + z ** 2 / (2 * tries)) / (1 + z ** 2 / tries);
  const wide = (z * Math.sqrt((share * (1 - share)) / tries + z ** 2 / (4 * tries ** 2))) / (1 + z ** 2 / tries);
  return [Math.max(0, middle - wide), Math.min(1, middle + wide)];
}
