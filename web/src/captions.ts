// Karaoke captions: what is being said, a few lines at a time, with each word lighting up as it falls.

import { make } from "./dom";
import type { Line, Word } from "./engine";

/** Most characters shown at once: three lines on a phone. */
const PAGE = 86;
/** Text appears this long before it is spoken, s. */
const LEAD = 0.25;

/** The words shown together. */
export type Page = Word[];

/** Cuts a line at the ends of sentences, or of clauses where a sentence is long, into pages that fit. */
export function pages(line: Line): Page[] {
  const sentences = split(line.words, /[.?!]$/).flatMap((sentence) =>
    size(sentence) > PAGE ? join(split(sentence, /[,:;.?!]$/)) : [sentence],
  );
  return join(sentences);
}

function split(words: Word[], end: RegExp): Page[] {
  const parts: Page[] = [[]];
  for (const word of words) {
    parts.at(-1)!.push(word);
    if (end.test(word[0])) parts.push([]);
  }
  return parts.filter((part) => part.length);
}

/** Joins neighbours for as long as they fit on one page. */
function join(parts: Page[]): Page[] {
  const joined: Page[] = [];
  for (const part of parts) {
    const last = joined.at(-1);
    if (last && size(last) + 1 + size(part) <= PAGE) last.push(...part);
    else joined.push([...part]);
  }
  return joined;
}

function size(words: Page): number {
  return words.reduce((total, [text]) => total + text.length + 1, -1);
}

export class Captions {
  private readonly pages: Page[];
  private shown: Page | undefined;
  private words: HTMLElement[] = [];
  private said = 0;

  constructor(
    private readonly box: HTMLElement,
    lines: Line[],
  ) {
    this.pages = lines.flatMap(pages);
  }

  /** Shows the page for the moment `t` and lights the words said so far. */
  update(t: number): void {
    const page = this.pages.findLast((page) => page[0]![1] - LEAD <= t) ?? this.pages[0]!;
    if (page !== this.shown) this.turnTo(page);
    const said = page.filter(([, start]) => start <= t).length;
    if (said === this.said) return;
    this.said = said;
    this.words.forEach((word, index) => word.classList.toggle("said", index < said));
  }

  private turnTo(page: Page): void {
    this.shown = page;
    this.said = 0;
    this.words = page.map(([text]) => make("span", {}, text));
    // A fresh paragraph, so that its entrance plays again.
    this.box.replaceChildren(make("p", {}, ...this.words.flatMap((word) => [word, " "])));
  }
}
