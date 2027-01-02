// First arrival in the lock and inspection before the door opens.
export function inspect(hits: number, sticking: number, residual: number, wrong: number, blind: number, heads: number) {
  const empty = (1 - residual) * Math.exp(-hits * sticking);
  const damaged = residual + (1 - residual - empty) * wrong;
  const good = (1 - residual - empty) * (1 - wrong);
  const missed = (empty + damaged) * blind;
  const pass = good + missed;
  return { empty, damaged, good, pass: pass ** heads, bad: pass ? missed / pass : null };
}
