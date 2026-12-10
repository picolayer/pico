// A surface: one way Pico opens, as Settings → View picks (the spotlight panel, the window or the
// island). The hotkey, the Dock icon and Open Pico in the menu bar all open the one picked; only
// its windows exist, so the others cost nothing.

import type { WebContents } from 'electron'
import type { SurfaceName } from '../shared/config'

export interface Surface {
  readonly name: SurfaceName
  /** Bring it up, with the cursor in the prompt. */
  show(): void
  /** The hotkey: up if it's away or behind, away if it's in front. */
  toggle(): void
  /** Put it away: Esc in an empty prompt, or a click beside it. */
  dismiss(): void
  /** Its page finished putting itself away (the island's closing animation). */
  closed(): void
  /** Whether `page` is one of its pages. */
  owns(page: WebContents): boolean
  /** Whether Pico needs to be a normal app now, with its menu bar (the window, while it's up). */
  wantsMenuBar(): boolean
  /** Its window takes the theme's background colour (one with a frame macOS draws). */
  setBackground(color: string): void
  /** Close its windows for good: another view was picked. */
  destroy(): void
}

/** What a surface needs from the rest of the app. */
export interface Context {
  /** It came up or went away: the Dock icon and menu bar may change with it, done when they have
   * (a window shown before Pico is a normal app again wouldn't get the menu bar). */
  changed(): Promise<void>
  /** The theme's window colour now. */
  background(): string
}
