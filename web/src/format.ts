// Numbers and units in words people use.

const LOCALE = "en-GB";
const STEPS: [number, string][] = [
  [1e12, "trillion"],
  [1e9, "billion"],
  [1e6, "million"],
];

/** A number with at most `digits` significant digits: 0.0123, 4.5, 27, 1,100. */
export function rounded(value: number, digits = 2): string {
  return value.toLocaleString(LOCALE, { maximumSignificantDigits: digits });
}

/** Any amount in words: "81", "6,561", "3.5 billion", "1.1 million billion". */
export function count(value: number, digits = 2): string {
  if (value < 999_500) return value < 100 ? rounded(value, digits) : Math.round(value).toLocaleString(LOCALE);
  // Past a thousand trillion the usual names mean little, so count in billions of billions.
  if (value >= 1e15) return `${count(value / 1e9, digits)} billion`;
  const [size, name] = STEPS.find(([size]) => value >= 0.9995 * size)!;
  return `${rounded(value / size, digits)} ${name}`;
}

const LENGTHS: [number, string][] = [
  [1, "m"],
  [1e-2, "cm"],
  [1e-3, "mm"],
  [1e-6, "micron"],
  [0, "nanometre"],
];

/** A length: "6.4 m", "24 cm", "5 microns", "0.2 nanometres". */
export function length(metres: number, digits = 2): string {
  const [size, name] = LENGTHS.find(([size]) => metres >= 0.9995 * size)!;
  const amount = rounded(metres / (size || 1e-9), digits);
  const plural = name.length > 2 && amount !== "1" ? "s" : "";
  return `${amount} ${name}${plural}`;
}

/** The longest round length (1, 2 or 5 of something) that fits in `room` pixels. */
export function scaleBar(metresPerPixel: number, room: number): { pixels: number; label: string } {
  const most = metresPerPixel * room;
  const decade = 10 ** Math.floor(Math.log10(most));
  const metres = decade * (most >= 5 * decade ? 5 : most >= 2 * decade ? 2 : 1);
  return { pixels: metres / metresPerPixel, label: length(metres, 1) };
}

/** How fast the clock runs, given real seconds per second of watching. Negative runs backwards. */
export function pace(clock: number): string {
  const speed = Math.abs(clock);
  // A third digit is for speeds that the viewer has chosen. Beyond them it would flicker: no machine keeps its pace that well.
  const digits = speed < 2 ? 3 : 2;
  const words =
    speed > 1.05
      ? `${rounded(speed, digits)} times real time`
      : speed > 0.95
        ? "real time"
        : `slowed ${count(Number((1 / speed).toPrecision(2)))} times`;
  return clock < 0 ? `backwards, ${words}` : words;
}

/** How often something happens. */
export function rate(hertz: number): string {
  if (hertz < 1) return `one cycle every ${rounded(1 / hertz)} seconds`;
  return `${count(Number(hertz.toPrecision(2)))} cycles a second`;
}

/** A length of time: "45 seconds", "2 minutes 5 seconds", "14 hours", "10 days", "390 trillion years". */
export function duration(seconds: number): string {
  const [HOUR, DAY, YEAR] = [3600, 86400, 365.25 * 86400];
  if (seconds >= YEAR) return `${count(seconds / YEAR)} years`;
  if (seconds >= 2 * DAY) return `${rounded(seconds / DAY)} days`;
  if (seconds >= 2 * HOUR) return `${rounded(seconds / HOUR)} hours`;
  if (seconds < 90) return `${rounded(seconds)} seconds`;
  const [minutes, rest] = [Math.floor(seconds / 60), Math.round(seconds % 60)];
  return `${plural(minutes, "minute")}${rest ? ` ${plural(rest, "second")}` : ""}`;
}

const MOMENTS: [number, string][] = [
  [1, "seconds"],
  [1e-3, "milliseconds"],
  [1e-6, "microseconds"],
  [0, "nanoseconds"],
];

/** How long a reaction takes: "3 milliseconds". What takes longer than two hours only counts as that. */
export function moment(seconds: number): string {
  if (seconds > 7200) return "hours";
  const [size, name] = MOMENTS.find(([size]) => seconds >= size)!;
  return `${rounded(Math.max(seconds / (size || 1e-9), 0.01))} ${name}`;
}

/** About how long something takes, to half a minute: "1 minute", "12½ minutes". */
export function minutes(seconds: number): string {
  const halves = Math.max(1, Math.round(seconds / 30));
  const amount = `${halves > 1 ? halves >> 1 : ""}${halves % 2 ? "½" : ""}`;
  return `${amount} minute${halves > 2 ? "s" : ""}`;
}

export function mass(kilograms: number): string {
  if (kilograms >= 1) return `${rounded(kilograms, 3)} kg`;
  return kilograms >= 1e-3 ? `${rounded(kilograms * 1e3)} g` : `${rounded(kilograms * 1e6)} mg`;
}

/** A sum of money that nobody knows exactly: "$8,000", "$1.6 million". */
export function dollars(sum: number): string {
  return `$${count(Number(sum.toPrecision(2)))}`;
}

/** Any quantity with its unit: "0.4 eV", "1.7 × 10⁻⁷ per step". Very small and very large ones are powers of ten. */
export function quantity(value: number, unit: string): string {
  const power = Math.floor(Math.log10(value));
  if (power >= -3 && power < 7) return `${rounded(value)} ${unit}`;
  const raised = [...String(power)].map((digit) => (digit === "-" ? "⁻" : "⁰¹²³⁴⁵⁶⁷⁸⁹"[Number(digit)])).join("");
  return `${rounded(value / 10 ** power)} × 10${raised} ${unit}`;
}

export function percent(share: number): string {
  return `${rounded(share * 100)} %`;
}

/** A place on the clock: 1:24. */
export function timecode(seconds: number): string {
  const whole = Math.floor(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

/** The same place, for reading aloud: "1 minute 24 seconds". */
export function spokenTime(seconds: number): string {
  const whole = Math.floor(seconds);
  return whole < 60 ? plural(whole, "second") : `${plural(Math.floor(whole / 60), "minute")} ${plural(whole % 60, "second")}`;
}

export function capital(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function plural(amount: number, unit: string): string {
  return `${amount} ${unit}${amount === 1 ? "" : "s"}`;
}

/** Settings as the tools take them, `name=value`, rounded, without those that have no effect. */
export function settings(all: Record<string, number | string>): string {
  const usual: Record<string, number> = { yaw: 0, pitch: 0, distance: 1, x: 0, y: 0, z: 0 };
  return Object.entries(all)
    .map(([name, value]) => [name, typeof value === "number" ? Number(value.toFixed(2)) : value] as const)
    .filter(([name, value]) => value !== usual[name])
    .map(([name, value]) => `${name}=${value}`)
    .join(" ");
}
