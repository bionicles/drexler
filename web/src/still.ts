// The still picture, shown where the moving one cannot run.

/** Shows it in the part of the page above `feet`, the texts of which one is shown at a time. */
export function showStill(picture: HTMLElement, feet: HTMLElement[]): void {
  document.body.dataset.picture = "still";
  const fit = () => {
    picture.style.bottom = `${Math.max(...feet.map((foot) => foot.offsetHeight))}px`;
  };
  // In the next frame, since others watch the size of the picture.
  const watch = new ResizeObserver(() => requestAnimationFrame(fit));
  for (const foot of feet) watch.observe(foot);
}
