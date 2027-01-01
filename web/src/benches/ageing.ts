// What gamma rays do to diamond, and how many years of natural radiation that stands for: the sums behind the test bench.

/** Energy of 100 eV, J. */
const HUNDRED = 1.602176634e-17;
/** What a year of natural radiation leaves in each kilogram, J: about a thousandth, from the ground and from space. */
const YEARLY = 1e-3;

/** What a source leaves behind in each kilogram, J, if it gives so many grays an hour. */
export function dose(grays: number, hours: number): number {
  return grays * hours;
}

/** The years in which nature would do as much. */
export function years(dose: number): number {
  return dose / YEARLY;
}

/** Flaws in so many kilograms, if every 100 eV leave so many. */
export function flaws(each: number, dose: number, kilograms: number): number {
  return (each * dose * kilograms) / HUNDRED;
}
