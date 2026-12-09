// Menus and popovers that open out of the panel are on the page, not in the panel or the island:
// when the island goes back into the notch or Pico loses focus, nothing would close them, and
// they stayed floating over the app you went to. They all close then.

const CLOSE = 'pico:close-menus'

/** Close every open menu and popover. */
export function closeMenus(): void {
  window.dispatchEvent(new Event(CLOSE))
}

/** Call `f` (which closes a menu) whenever menus should close. Returns the unsubscribe. */
export function onCloseMenus(f: () => void): () => void {
  window.addEventListener(CLOSE, f)
  return () => window.removeEventListener(CLOSE, f)
}

/** Back to the prompt once a menu closes (instead of the button that opened it, which then wore
 * a focus ring): typing goes to the prompt. */
export function focusPrompt(e?: Event): void {
  e?.preventDefault()
  document.querySelector<HTMLElement>('[aria-label="Message to Pico"]')?.focus()
}
