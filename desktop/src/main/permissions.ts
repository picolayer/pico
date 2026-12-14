// What macOS has to allow Pico, for what it does (Settings → Permissions): to see the screen (a
// screenshot or recording by the prompt) and to hear the microphone (dictation installed in Pico).
// macOS keeps the say in System Settings → Privacy & Security; Pico asks once, then opens it there.
// In tests, PICO_SCREEN_ACCESS and PICO_MICROPHONE_ACCESS say what macOS would.

import { shell, systemPreferences } from 'electron'
import { PRIVACIES, type Access, type Privacy } from '../shared/api'
import { askScreen } from './mac'

const OVERRIDE: Record<Privacy, string> = { screen: 'PICO_SCREEN_ACCESS', microphone: 'PICO_MICROPHONE_ACCESS' }

/** What macOS says of `what` now. */
export function access(what: Privacy): Access {
  const said =
    process.env[OVERRIDE[what]] ??
    // A stand-in screenshot tool (tests) needs nothing of macOS.
    (what === 'screen' && process.env.PICO_SCREENCAPTURE ? 'granted' : systemPreferences.getMediaAccessStatus(what))
  return said === 'granted' || said === 'denied' || said === 'not-determined' ? said : 'denied'
}

/** What macOS says of each. */
export function accesses(): Record<Privacy, Access> {
  return Object.fromEntries(PRIVACIES.map((p) => [p, access(p)])) as Record<Privacy, Access>
}

/** macOS asked to allow `what` (once: after that, it's System Settings), and what it says then. */
export async function ask(what: Privacy): Promise<Access> {
  if (!process.env[OVERRIDE[what]]) {
    if (what === 'microphone') await systemPreferences.askForMediaAccess('microphone')
    else askScreen()
  }
  return access(what)
}

/** System Settings, where macOS lets apps do `what`. Pico isn't in its Screen Recording list until
 * it asks (and a new build, signed anew, is a new app there), so it asks first. */
export function openPrivacy(what: Privacy): void {
  if (what === 'screen' && !process.env[OVERRIDE.screen] && access('screen') !== 'granted') askScreen()
  const pane = what === 'microphone' ? 'Privacy_Microphone' : 'Privacy_ScreenCapture'
  void shell.openExternal(`x-apple.systempreferences:com.apple.preference.security?${pane}`)
}
