// A small client for the Chrome DevTools Protocol: enough to load a page, touch it and photograph it.

type Json = Record<string, unknown>;
interface Answer {
  id?: number;
  sessionId?: string;
  method?: string;
  params?: Json;
  result?: Json;
  error?: { message: string };
}

/** Something that carries protocol messages both ways. */
export interface Wire {
  send(message: string): void;
  receive(listener: (message: string) => void): void;
}

export class Tab {
  /** Errors the page has reported: exceptions, console errors, failed requests. */
  readonly errors: string[] = [];
  /** Counts messages across all tabs, since they share one wire. */
  private static id = 0;
  private readonly waiting = new Map<number, { done(result: Json): void; failed(reason: Error): void }>();

  private constructor(
    private readonly wire: Wire,
    private session?: string,
  ) {
    wire.receive((text) => this.receive(JSON.parse(text) as Answer));
  }

  /** Opens a new tab in the browser at the other end of `wire`. */
  static async open(wire: Wire): Promise<Tab> {
    const tab = new Tab(wire);
    const { targetId } = await tab.send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await tab.send("Target.attachToTarget", { targetId, flatten: true });
    tab.session = sessionId as string;
    for (const domain of ["Page", "Runtime", "Log", "Network"]) await tab.send(`${domain}.enable`);
    return tab;
  }

  send(method: string, params: Json = {}): Promise<Json> {
    const id = ++Tab.id;
    this.wire.send(JSON.stringify({ id, method, params, sessionId: this.session }));
    return new Promise((done, failed) => this.waiting.set(id, { done, failed }));
  }

  /** Runs an expression in the page and returns its value. */
  async run<T = unknown>(expression: string): Promise<T> {
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", {
      expression,
      awaitPromise: true,
      returnByValue: true,
      userGesture: true,
    });
    if (exceptionDetails) throw new Error(`${expression}: ${JSON.stringify(exceptionDetails)}`);
    return (result as { value: T }).value;
  }

  /** Waits until an expression becomes true. */
  async until(expression: string, seconds = 60): Promise<void> {
    const deadline = Date.now() + seconds * 1000;
    while (!(await this.run<boolean>(`!!(${expression})`))) {
      if (Date.now() > deadline) throw new Error(`waited ${seconds} s for ${expression}`);
      await Bun.sleep(100);
    }
  }

  async photograph(path: string): Promise<void> {
    const { data } = await this.send("Page.captureScreenshot", { format: "png" });
    await Bun.write(path, Buffer.from(data as string, "base64"));
  }

  private receive(answer: Answer): void {
    const { id, method, params, result, error } = answer;
    if (id !== undefined) {
      const waiting = this.waiting.get(id);
      if (!waiting) return;
      this.waiting.delete(id);
      if (error) waiting.failed(new Error(error.message));
      else waiting.done(result ?? {});
    } else if (answer.sessionId !== this.session) {
      return;
    } else if (method === "Runtime.exceptionThrown" || method === "Network.loadingFailed") {
      if (!params?.canceled) this.errors.push(`${method} ${JSON.stringify(params)}`);
    } else if (method === "Runtime.consoleAPICalled" && params?.type === "error") {
      this.errors.push(JSON.stringify(params.args));
    } else if (method === "Log.entryAdded" && (params?.entry as Json).level === "error") {
      this.errors.push(JSON.stringify(params?.entry));
    }
  }
}
