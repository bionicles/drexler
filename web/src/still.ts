// The still picture, shown where the moving one cannot run.

/** What both posters show. */
const SHOWN = "A still drawing: a finished car rolls out of the factory’s last room into a sealed sleeve.";

export class Still {
  private readonly watch: ResizeObserver;

  /** It fills the part of the page above `feet`, the texts of which one is shown at a time. */
  constructor(
    private readonly picture: HTMLElement,
    private readonly canvas: HTMLElement,
    private readonly feet: HTMLElement[],
  ) {
    const fit = () => (picture.style.bottom = `${Math.max(...feet.map((foot) => foot.offsetHeight))}px`);
    // In the next frame, since others watch the size of the picture.
    this.watch = new ResizeObserver(() => requestAnimationFrame(fit));
  }

  show(): void {
    document.body.dataset.picture = "still";
    // Nothing on the canvas can be turned now, so keys and screen readers pass it by.
    this.canvas.inert = true;
    this.picture.setAttribute("role", "img");
    this.picture.setAttribute("aria-label", SHOWN);
    for (const foot of this.feet) this.watch.observe(foot);
  }

  /** Makes room for the moving picture. */
  hide(): void {
    this.watch.disconnect();
    document.body.dataset.picture = "live";
    this.canvas.inert = false;
    this.picture.removeAttribute("role");
    this.picture.removeAttribute("aria-label");
    this.picture.style.removeProperty("bottom");
  }
}
