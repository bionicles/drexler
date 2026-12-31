// How heat gets through a stack of thin layers that only touch: the sums behind the test bench.

/** A stack of layers alike. Lengths in metres. */
export interface Stack {
  layers: number;
  thick: number;
  /** What a square metre of contact lets through for each degree, W/(m²·K). */
  contact: number;
}

/** What thick silicon conducts, W/(m·K), and how far heat runs in it until something scatters it, m. */
const SILICON = 148;
const FREE = 0.3e-6;

/** How well one layer conducts, W/(m·K): where it is thinner than heat runs freely, its faces get in the way. */
export function inside(thick: number): number {
  return SILICON / (1 + FREE / thick);
}

/** What the layers and what the contacts between them hold up, K for each W/m². */
export function resists({ layers, thick, contact }: Stack): { layers: number; contacts: number } {
  return { layers: (layers * thick) / inside(thick), contacts: (layers - 1) / contact };
}

/** How well the whole stack conducts, as if it were one material, W/(m·K). */
export function conducts(stack: Stack): number {
  const { layers, contacts } = resists(stack);
  return (stack.layers * stack.thick) / (layers + contacts);
}

/** How warm it is from top to bottom, 1 to 0: at the upper and at the lower face of each layer. */
export function steps(stack: Stack): [upper: number, lower: number][] {
  const { layers, contacts } = resists(stack);
  const whole = layers + contacts;
  const [layer, contact] = [layers / stack.layers / whole, stack.layers > 1 ? contacts / (stack.layers - 1) / whole : 0];
  return Array.from({ length: stack.layers }, (_, n) => {
    const upper = 1 - n * (layer + contact);
    return [upper, upper - layer];
  });
}
