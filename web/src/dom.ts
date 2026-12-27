// Small helpers for building and finding elements.

type Child = Node | string | false | undefined;

/** Finds an element that must exist. */
export function find<T extends HTMLElement = HTMLElement>(selector: string, root: ParentNode = document): T {
  const element = root.querySelector<T>(selector);
  if (!element) throw new Error(`the page has no ${selector}`);
  return element;
}

/** Makes an element from a tag with optional classes ("p.note"), its attributes and its children. */
export function make(tag: string, attributes: Record<string, string>, ...children: Child[]): HTMLElement {
  const [name, ...classes] = tag.split(".");
  const element = document.createElement(name!);
  if (classes.length) element.className = classes.join(" ");
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  element.append(...children.filter((child): child is Node | string => !!child));
  return element;
}

/** Sets text only when it differs, so unchanged read-outs cost nothing. */
export function write(element: Element, text: string): void {
  if (element.textContent !== text) element.textContent = text;
}

/**
 * Makes `box` hold `fresh`, but touches only what differs, so that what is being read stays where it is. For things that
 * nobody listens to: what stays keeps its old listeners.
 */
export function renew(box: Element, ...fresh: Node[]): void {
  const old = [...box.childNodes];
  const shell = (node: Node) => node.cloneNode(false);
  fresh.forEach((node, index) => {
    const before = old[index];
    if (!before) box.append(node);
    else if (before.isEqualNode(node)) return;
    else if (before instanceof Element && shell(before).isEqualNode(shell(node))) renew(before, ...node.childNodes);
    else before.replaceWith(node);
  });
  for (const node of old.slice(fresh.length)) node.remove();
}

/** Reads and sets a toggle button. */
export function press(button: Element, on: boolean): void {
  button.setAttribute("aria-pressed", String(on));
}

/** True for elements that already do something of their own with the space bar and the arrows. */
export function isControl(target: EventTarget | null): boolean {
  return target instanceof Element && !!target.closest("button, a, input, select, summary");
}
