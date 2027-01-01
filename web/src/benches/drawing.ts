// What benches for single reactions draw: a few dozen atoms as balls, and the energy on their way.

import { make } from "../dom";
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

/** Some dozen atoms in several pictures: what they are, and where they are in each, Å, one number after the other. */
export interface Course {
  atoms: Element[];
  places: number[][];
}

/** All atoms at a step, which may lie between two pictures, for somebody who sways to and fro in front of them. */
export function seen({ atoms, places }: Course, step: number, seconds: number, fill: (index: number, name: Element) => string): Ball[] {
  const before = Math.min(Math.floor(step), places.length - 2);
  const pair = [places[before]!, places[before + 1]!] as const;
  const turn = 0.45 + 0.3 * Math.sin(0.4 * seconds);
  const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
  return atoms.map((name, index) => {
    const [x, y, z] = [0, 1, 2].map((axis) => between(pair.map((place) => place[3 * index + axis]!), step - before)) as [number, number, number];
    return { x: x * cos + y * sin, deep: y * cos - x * sin, z, size: SIZE[name], fill: fill(index, name), clear: 1 };
  });
}

/** What the colours of balls stand for, with what is special in a picture. */
export const colours = (special: string) => make("small", {}, `Purple is germanium, white is hydrogen, and red is the carbon from the gas. ${special}`);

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

/** A chart of energies, eV, against a distance, Å, from the first one at the left to the last one at the right. */
export class Energies {
  private readonly left: number;
  private readonly right: number;
  private readonly top = 10;
  private readonly bottom: number;

  constructor(
    private readonly paper: Paper,
    private readonly ends: [first: number, last: number],
    private readonly levels: [low: number, high: number],
    lines: number[],
    marks: number[],
  ) {
    const { pen, width, height, colour } = paper;
    [this.right, this.bottom] = [width - 8, height - 23];
    pen.font = `13px ${getComputedStyle(pen.canvas).fontFamily}`;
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
    const tick = (label: string, value: number) => {
      const half = pen.measureText(label).width / 2;
      pen.fillText(label, Math.max(this.left, Math.min(width - half, this.across(value))), this.bottom + 13);
    };
    if (marks.length) for (const mark of marks) tick(`${mark} Å`, mark);
    else for (const fraction of [0, 0.5, 1]) tick(`${fraction * 100}%`, this.ends[1] * fraction);
  }

  across(apart: number): number {
    const [first, last] = this.ends;
    return this.left + ((apart - first) / (last - first)) * (this.right - this.left);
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
    if (name === "quiet") pen.setLineDash([5, 4]);
    pen.beginPath();
    pen.rect(this.left, 0, this.right - this.left, this.bottom);
    pen.clip();
    pen.beginPath();
    for (const [apart, energy] of way) pen.lineTo(this.across(apart), this.up(energy));
    pen.stroke();
    pen.restore();
  }

  label(text: string, [apart, energy]: Way[number], name: "ink" | "quiet", below: number): void {
    const { pen, colour, width } = this.paper;
    const half = pen.measureText(text).width / 2 + 2;
    const x = Math.min(width - half, Math.max(this.left + half, this.across(apart)));
    const y = Math.max(this.top, this.up(energy) + below);
    pen.lineWidth = 4;
    pen.strokeStyle = colour("paper");
    pen.strokeText(text, x, y);
    pen.fillStyle = colour(name);
    pen.fillText(text, x, y);
  }

  /** Where things are now, if that is still in the picture. */
  here([apart, energy]: Way[number]): void {
    const { pen, colour } = this.paper;
    if (energy < this.levels[0] || this.across(apart) < this.left || this.across(apart) > this.right) return;
    pen.beginPath();
    pen.arc(this.across(apart), this.up(energy), 6, 0, 2 * Math.PI);
    pen.fillStyle = colour("coral");
    pen.fill();
    pen.lineWidth = 2;
    pen.strokeStyle = colour("paper");
    pen.stroke();
  }
}
