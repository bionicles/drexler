// What has gone wrong, over the picture in every mode, until it is put right.

import { find, make } from "./dom";

/** Tells the viewer, and offers to `retry` if that can help. No text takes the notice away. */
export function notify(text = "", retry?: () => void): void {
  const button = retry && make("button.plain", { type: "button" }, "Try again");
  if (button) button.addEventListener("click", retry);
  // The empty region stays on the page, so that screen readers hear of what appears in it.
  find("#notice").replaceChildren(...(text ? [make("div.tag", {}, make("p", {}, text), button)] : []));
}
