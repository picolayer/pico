// The hotkey as config.toml writes it ("alt+shift+space") and as Electron registers it
// ("Alt+Shift+Space").

import { SaidError } from './i18n'

const MODIFIERS: Record<string, string> = {
  cmd: 'Command',
  command: 'Command',
  super: 'Command',
  ctrl: 'Control',
  control: 'Control',
  alt: 'Alt',
  option: 'Alt',
  shift: 'Shift',
}

const KEYS: Record<string, string> = {
  space: 'Space',
  enter: 'Return',
  return: 'Return',
  tab: 'Tab',
  escape: 'Escape',
  esc: 'Escape',
  up: 'Up',
  down: 'Down',
  left: 'Left',
  right: 'Right',
  backspace: 'Backspace',
  delete: 'Delete',
  home: 'Home',
  end: 'End',
  pageup: 'PageUp',
  pagedown: 'PageDown',
  comma: ',',
  period: '.',
  slash: '/',
  semicolon: ';',
  quote: "'",
  backquote: '`',
  minus: '-',
  equal: '=',
}

/** `written` as an Electron accelerator, or why it isn't a key. */
export function accelerator(written: string): string {
  const parts = written.split('+').map((p) => p.trim().toLowerCase())
  const key = parts.pop() ?? ''
  const mods = parts.map((p) => {
    const m = Object.hasOwn(MODIFIERS, p) ? MODIFIERS[p] : undefined
    if (!m) throw new SaidError((t) => t.problems.notModifier(written, p))
    return m
  })
  let k = Object.hasOwn(KEYS, key) ? KEYS[key] : undefined
  if (!k && /^[a-z0-9]$/.test(key)) k = key.toUpperCase()
  if (!k && /^f([1-9]|1[0-9]|2[0-4])$/.test(key)) k = key.toUpperCase()
  if (!k && key.length === 1 && /[,./;'`\-=[\]\\]/.test(key)) k = key
  if (!k) throw new SaidError((t) => t.problems.noKeyNamed(written, key))
  if (mods.length === 0) throw new SaidError((t) => t.problems.needsModifier(written))
  return [...new Set(mods), k].join('+')
}
