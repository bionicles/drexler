// Keeps the screen from going dark during the tour: nobody touches it for minutes on end.

export class Awake {
  private lock: WakeLockSentinel | undefined;
  private wanted = false;

  /** Asks the system to keep the screen on, or lets it sleep again. */
  async keep(wanted: boolean): Promise<void> {
    if (wanted === this.wanted) return;
    this.wanted = wanted;
    if (!wanted) {
      await this.lock?.release();
      this.lock = undefined;
      return;
    }
    // Some browsers cannot, and a low battery may forbid it. The tour works without.
    const lock = await navigator.wakeLock?.request("screen").catch(() => undefined);
    // The answer takes a moment, in which the viewer may have paused.
    if (this.wanted) this.lock = lock;
    else await lock?.release();
  }
}
