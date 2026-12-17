import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  activateFocusTrap,
  getFocusableElements,
  isCommandPaletteShortcut,
} from './keyboard';

function mount(html: string): HTMLElement {
  const host = document.createElement('div');
  host.innerHTML = html;
  document.body.appendChild(host);
  return host;
}

function pressTab(target: HTMLElement, init: KeyboardEventInit = {}): KeyboardEvent {
  const event = new KeyboardEvent('keydown', {
    key: 'Tab',
    bubbles: true,
    cancelable: true,
    ...init,
  });
  target.dispatchEvent(event);
  return event;
}

describe('getFocusableElements', () => {
  it('returns focusable descendants in document order', () => {
    const host = mount(`
      <div id="trap">
        <button id="first">first</button>
        <a id="link" href="https://example.com">link</a>
        <input id="input" />
        <button id="last">last</button>
      </div>
    `);
    const trap = host.querySelector<HTMLElement>('#trap');
    expect(trap).not.toBeNull();
    const ids = getFocusableElements(trap as HTMLElement).map((el) => el.id);
    expect(ids).toEqual(['first', 'link', 'input', 'last']);
  });

  it('skips disabled, hidden and explicitly untabbable elements', () => {
    const host = mount(`
      <div id="trap">
        <button id="enabled">enabled</button>
        <button id="disabled" disabled>disabled</button>
        <button id="untabbable" tabindex="-1">untabbable</button>
        <div hidden><button id="hidden">hidden</button></div>
        <span tabindex="0" id="spanned">spanned</span>
      </div>
    `);
    const ids = getFocusableElements(host.querySelector('#trap') as HTMLElement).map((el) => el.id);
    expect(ids).toEqual(['enabled', 'spanned']);
  });
});

describe('activateFocusTrap', () => {
  beforeEach(() => {
    document.body.innerHTML = '';
  });

  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('moves focus into the container on activation and restores it afterwards', () => {
    const host = mount(`
      <button id="outside">outside</button>
      <div id="trap">
        <button id="inside-first">inside first</button>
        <button id="inside-last">inside last</button>
      </div>
    `);
    const outside = host.querySelector<HTMLButtonElement>('#outside') as HTMLButtonElement;
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    outside.focus();
    expect(document.activeElement).toBe(outside);

    const deactivate = activateFocusTrap(trap);
    expect(document.activeElement?.id).toBe('inside-first');

    deactivate();
    expect(document.activeElement).toBe(outside);
  });

  it('wraps forward from the last element to the first', () => {
    const host = mount(`
      <div id="trap">
        <button id="first">first</button>
        <button id="last">last</button>
      </div>
    `);
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    const deactivate = activateFocusTrap(trap);
    const last = host.querySelector<HTMLButtonElement>('#last') as HTMLButtonElement;
    last.focus();

    const event = pressTab(last);
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement?.id).toBe('first');
    deactivate();
  });

  it('wraps backwards from the first element to the last', () => {
    const host = mount(`
      <div id="trap">
        <button id="first">first</button>
        <button id="last">last</button>
      </div>
    `);
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    const deactivate = activateFocusTrap(trap);
    const first = host.querySelector<HTMLButtonElement>('#first') as HTMLButtonElement;
    first.focus();

    const event = pressTab(first, { shiftKey: true });
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement?.id).toBe('last');
    deactivate();
  });

  it('leaves tabbing in the middle of the trap to the browser', () => {
    const host = mount(`
      <div id="trap">
        <button id="first">first</button>
        <button id="middle">middle</button>
        <button id="last">last</button>
      </div>
    `);
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    const deactivate = activateFocusTrap(trap);
    const middle = host.querySelector<HTMLButtonElement>('#middle') as HTMLButtonElement;
    middle.focus();

    const event = pressTab(middle);
    expect(event.defaultPrevented).toBe(false);
    deactivate();
  });

  it('invokes the escape handler only when one is provided', () => {
    const host = mount(`<div id="trap"><button id="first">first</button></div>`);
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    const onEscape = vi.fn();

    const deactivateWithHandler = activateFocusTrap(trap, { onEscape });
    const escape = new KeyboardEvent('keydown', {
      key: 'Escape',
      bubbles: true,
      cancelable: true,
    });
    trap.dispatchEvent(escape);
    expect(onEscape).toHaveBeenCalledTimes(1);
    expect(escape.defaultPrevented).toBe(true);
    deactivateWithHandler();

    const deactivateWithoutHandler = activateFocusTrap(trap);
    trap.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
    );
    expect(onEscape).toHaveBeenCalledTimes(1);
    deactivateWithoutHandler();
  });

  it('stops listening once deactivated', () => {
    const host = mount(`
      <div id="trap">
        <button id="first">first</button>
        <button id="last">last</button>
      </div>
    `);
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    const onEscape = vi.fn();
    const deactivate = activateFocusTrap(trap, { onEscape });
    deactivate();

    trap.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
    );
    expect(onEscape).not.toHaveBeenCalled();
  });

  it('keeps the previous focus target when it left the document', () => {
    const host = mount(`
      <div id="outside-wrap"><button id="outside">outside</button></div>
      <div id="trap"><button id="first">first</button></div>
    `);
    const outside = host.querySelector<HTMLButtonElement>('#outside') as HTMLButtonElement;
    const trap = host.querySelector<HTMLElement>('#trap') as HTMLElement;
    outside.focus();

    const deactivate = activateFocusTrap(trap);
    outside.remove();
    expect(() => { deactivate(); }).not.toThrow();
    expect(document.activeElement).not.toBe(outside);
  });
});

describe('isCommandPaletteShortcut', () => {
  function shortcut(init: KeyboardEventInit): boolean {
    return isCommandPaletteShortcut(new KeyboardEvent('keydown', init));
  }

  it('accepts Ctrl+K and Cmd+K', () => {
    expect(shortcut({ key: 'k', ctrlKey: true })).toBe(true);
    expect(shortcut({ key: 'k', metaKey: true })).toBe(true);
    expect(shortcut({ key: 'K', ctrlKey: true })).toBe(true);
  });

  it('rejects conflicting modifier combinations and other keys', () => {
    expect(shortcut({ key: 'k' })).toBe(false);
    expect(shortcut({ key: 'k', ctrlKey: true, altKey: true })).toBe(false);
    expect(shortcut({ key: 'j', ctrlKey: true })).toBe(false);
    expect(shortcut({ key: 'k', ctrlKey: true, shiftKey: true })).toBe(false);
  });
});
