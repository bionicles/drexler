// The tour to read: everything that is said, chapter by chapter. It needs neither the picture nor the sound.

import { make } from "../dom";
import type { Chapter, Line, Timeline } from "../engine";
import type { Sheet } from "./sheet";

/** `watch` goes to a moment of the tour. */
export function fillTranscript(sheet: Sheet, { chapters }: Timeline, watch: (t: number) => void): void {
  const from = ({ title, start }: Chapter) => {
    const button = make("button.plain", { type: "button", "data-start": String(start), title: `Watch from ${title}` });
    button.addEventListener("click", () => watch(start));
    return button;
  };
  sheet.page.replaceChildren(
    make("p.lead", {}, "Select a time to play that chapter at your chosen speed."),
    ...chapters.map((chapter) =>
      make("section.told", {}, make("header", {}, make("h3", {}, chapter.title), from(chapter)), ...chapter.lines.map(said)),
    ),
  );
}

function said({ words }: Line): HTMLElement {
  return make("p", {}, words.map(([text]) => text).join(" "));
}
