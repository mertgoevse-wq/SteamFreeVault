const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(',');

function isRendered(element: HTMLElement): boolean {
  if (element.hidden || element.closest('[hidden]')) {
    return false;
  }
  if (element.getAttribute('aria-hidden') === 'true') {
    return false;
  }
  // jsdom does not implement layout, so offsetParent is always null there.
  // Only trust it when a real layout engine reports a box.
  return element.getClientRects().length > 0 || element.offsetParent === null;
}

export function getFocusableElements(container: HTMLElement): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    (element) =>
      !element.hasAttribute('disabled') &&
      element.getAttribute('tabindex') !== '-1' &&
      isRendered(element),
  );
}

export interface FocusTrapOptions {
  onEscape?: () => void;
}

function focusSafely(element: HTMLElement | null): void {
  if (!element || !document.contains(element)) {
    return;
  }
  element.focus();
}

export function activateFocusTrap(
  container: HTMLElement,
  options: FocusTrapOptions = {},
): () => void {
  const previouslyFocused = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const initial = getFocusableElements(container)[0] ?? null;
  focusSafely(initial);

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      if (options.onEscape) {
        event.preventDefault();
        options.onEscape();
      }
      return;
    }
    if (event.key !== 'Tab') {
      return;
    }
    const focusable = getFocusableElements(container);
    if (focusable.length === 0) {
      event.preventDefault();
      return;
    }
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (!first || !last) {
      return;
    }
    const active = document.activeElement;
    if (event.shiftKey) {
      if (active === first || !container.contains(active)) {
        event.preventDefault();
        last.focus();
      }
      return;
    }
    if (active === last || !container.contains(active)) {
      event.preventDefault();
      first.focus();
    }
  };

  container.addEventListener('keydown', onKeyDown);

  return () => {
    container.removeEventListener('keydown', onKeyDown);
    focusSafely(previouslyFocused);
  };
}

export function isCommandPaletteShortcut(event: KeyboardEvent): boolean {
  if (event.altKey || event.shiftKey) {
    return false;
  }
  if (!event.ctrlKey && !event.metaKey) {
    return false;
  }
  return event.key.toLowerCase() === 'k';
}
