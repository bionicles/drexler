// Chance that is the same every time.

/** Two independent numbers from a bell curve of width one. The same `index` always gives the same ones. */
export function bell(index: number): [number, number] {
  // Steps that never repeat fill the square evenly.
  const [u, v] = [(0.5 + index * 0.7548776662466927) % 1, (0.5 + index * 0.5698402909980532) % 1];
  const far = Math.sqrt(-2 * Math.log(1 - u));
  return [far * Math.cos(2 * Math.PI * v), far * Math.sin(2 * Math.PI * v)];
}
