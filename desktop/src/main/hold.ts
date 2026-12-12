// Pico held where it is while something of macOS's is in front for it (the screenshot tool, a file
// picker): the panel and the island go away when they lose the keyboard, but not then. Both ask
// here before going.

let holds = 0

/** Whether Pico is being held where it is. */
export const held = (): boolean => holds > 0

/** Do `f` with Pico held where it is, then let it go. */
export async function whileHeld<T>(f: () => Promise<T>): Promise<T> {
  holds++
  try {
    return await f()
  } finally {
    holds--
  }
}
