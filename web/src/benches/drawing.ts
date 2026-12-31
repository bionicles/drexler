// What benches for single reactions draw: a few dozen atoms as balls, and the energy on their way.

import type { Paper } from "./bench";
import type { Way } from "./crossing";

export type Element = "C" | "H" | "Ge";

/** Radii as they are drawn, Å: smaller than atoms are, so that one can see the bonds. */
export const SIZE: Record<Element, number> = { C: 0.8, H: 0.5, Ge: 1.05 };

/** An atom as it is seen: Å to the right, up, and away from whoever looks. */
export interface Ball {
  x: number;
  z: number;
  deep: number;
  size: number;
  fill: string;
  /** 1 if it is there, less while it comes or goes. */
  clear: number;
}

/** Draws balls, the farthest first. The picture is `tall` Å high, and its middle is at `middle`. */
export function balls({ pen, width, height, colour }: Paper, all: Ball[], tall: number, middle: number): void {
  const scale = height / tall;
  pen.strokeStyle = colour("outline");
  pen.lineWidth = 1;
  for (const { x, z, size, fill, clear } of all.sort((a, b) => b.deep - a.deep)) {
    pen.globalAlpha = clear;
    pen.beginPath();
    pen.arc(0.5 * width + x * scale, 0.5 * height - (z - middle) * scale, size * scale, 0, 2 * Math.PI);
    pen.fillStyle = fill;
    pen.fill();
    pen.stroke();
  }
  pen.globalAlpha = 1;
}

/** Where a value lies between the two neighbours of `step`. */
export function between(values: number[], step: number): number {
  const before = Math.min(Math.floor(step), values.length - 2);
  return values[before]! + (step - before) * (values[before + 1]! - values[before]!);
}

/** A chart of energies, eV, against a distance, Å, that shrinks from left to right. */
export class Energies {
  private readonly left: number;
  private readonly right: number;
  private readonly top = 10;
  private readonly bottom: number;

  constructor(
    private readonly paper: Paper,
    private readonly apart: [far: number, near: number],
    private readonly levels: [low: number, high: number],
    lines: number[],
    marks: number[],
    name: string,
  ) {
    const { pen, width, height, colour } = paper;
    [this.right, this.bottom] = [width - 8, height - 34];
    pen.font = `12px ${getComputedStyle(pen.canvas).fontFamily}`;
    pen.textBaseline = "middle";
    const names = lines.map((energy) => `${energy < 0 ? "−" : ""}${Math.abs(energy)} eV`);
    this.left = Math.ceil(Math.max(...names.map((name) => pen.measureText(name).width))) + 6;
    lines.forEach((energy, index) => {
      this.level(energy, "line");
      pen.fillStyle = colour("quiet");
      pen.textAlign = "right";
      pen.fillText(names[index]!, this.left - 6, this.up(energy));
    });
    pen.textAlign = "center";
    for (const mark of marks) pen.fillText(`${mark} Å`, this.across(mark), this.bottom + 12);
    pen.fillText(name, 0.5 * (this.left + this.right), this.bottom + 27);
  }

  across(apart: number): number {
    const [far, near] = this.apart;
    return this.left + ((far - apart) / (far - near)) * (this.right - this.left);
  }

  up(energy: number): number {
    const [low, high] = this.levels;
    return this.bottom - ((energy - low) / (high - low)) * (this.bottom - this.top);
  }

  /** A line at one energy from side to side. */
  level(energy: number, name: "line" | "ink", dashes: number[] = []): void {
    const { pen, colour } = this.paper;
    pen.strokeStyle = colour(name);
    pen.lineWidth = 1;
    pen.setLineDash(dashes);
    pen.beginPath();
    pen.moveTo(this.left, this.up(energy));
    pen.lineTo(this.right, this.up(energy));
    pen.stroke();
    pen.setLineDash([]);
  }

  line(way: Way, name: "quiet" | "coral"): void {
    const { pen, colour } = this.paper;
    pen.strokeStyle = colour(name);
    pen.lineWidth = 2;
    pen.lineJoin = "round";
    pen.save();
    pen.beginPath();
    pen.rect(this.left, 0, this.right - this.left, this.bottom);
    pen.clip();
    pen.beginPath();
    for (const [apart, energy] of way) pen.lineTo(this.across(apart), this.up(energy));
    pen.stroke();
    pen.restore();
  }

  label(text: string, [apart, energy]: Way[number], name: "ink" | "quiet", below: number): void {
    this.paper.pen.fillStyle = this.paper.colour(name);
    this.paper.pen.fillText(text, this.across(apart), this.up(energy) + below);
  }

  /** Where things are now, if that is still in the picture. */
  here([apart, energy]: Way[number]): void {
    const { pen, colour } = this.paper;
    if (energy < this.levels[0] || apart > this.apart[0]) return;
    pen.beginPath();
    pen.arc(this.across(apart), this.up(energy), 6, 0, 2 * Math.PI);
    pen.fillStyle = colour("coral");
    pen.fill();
    pen.lineWidth = 2;
    pen.strokeStyle = colour("paper");
    pen.stroke();
  }
}
