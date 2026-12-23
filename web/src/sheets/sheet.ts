// A page of notes that slides in: from the bottom on phones, from the side on wide screens.

import { find } from "../dom";

/** Dragged down further than this, a sheet closes, px. */
const DISMISS = 90;

export class Sheet {
  private static open: Sheet | undefined;
  readonly page: HTMLElement;
  private readonly element: HTMLElement;
  private opener: Element | null = null;

  constructor(private readonly id: string) {
    this.element = find(`#${id}`);
    this.page = find(".page", this.element);
    find(".close", this.element).addEventListener("click", () => this.close());
    this.element.addEventListener("keydown", (event) => {
      if (event.key === "Escape") this.close();
    });
    this.drag(find("header", this.element));
  }

  /** Closes whichever sheet is open. */
  static closeAll(): void {
    Sheet.open?.close();
  }

  toggle(): void {
    if (Sheet.open === this) this.close();
    else this.show();
  }

  show(): void {
    this.opener = document.activeElement;
    Sheet.open?.close();
    Sheet.open = this;
    this.element.inert = false;
    document.body.dataset.sheet = this.id;
    this.page.scrollTop = 0;
    find(".close", this.element).focus({ preventScroll: true });
  }

  close(): void {
    Sheet.open = undefined;
    this.element.inert = true;
    delete document.body.dataset.sheet;
    if (this.opener instanceof HTMLElement) this.opener.focus({ preventScroll: true });
  }

  /** Lets a finger pull the sheet down by its heading. */
  private drag(handle: HTMLElement): void {
    let from: number | undefined;
    const pulled = (event: PointerEvent) => Math.max(0, event.clientY - (from ?? event.clientY));
    handle.addEventListener("pointerdown", (event) => {
      if (event.target instanceof Element && event.target.closest("button")) return;
      from = event.clientY;
      handle.setPointerCapture(event.pointerId);
      this.element.classList.add("held");
    });
    handle.addEventListener("pointermove", (event) => {
      this.element.style.setProperty("--pulled", `${pulled(event)}px`);
    });
    const release = (event: PointerEvent) => {
      const far = pulled(event) > DISMISS;
      from = undefined;
      this.element.classList.remove("held");
      this.element.style.removeProperty("--pulled");
      if (far) this.close();
    };
    handle.addEventListener("pointerup", release);
    handle.addEventListener("pointercancel", release);
  }
}
