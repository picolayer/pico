// config.toml and the themes folder: read, written one setting at a time (keeping the file's
// comments), and watched, so a change from Settings or by hand applies at once.

import {
  type FSWatcher,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  renameSync,
  statSync,
  watch,
  writeFileSync,
} from 'node:fs'
import { join } from 'node:path'
import { type Config, parse, template } from '../shared/config'
import { type Setting, set } from '../shared/edit'
import { type Messages, type Said, sayError } from '../shared/i18n'
import { withFiles } from '../shared/themes'

export function settingsFiles(dir: string) {
  const configPath = join(dir, 'config.toml')
  const themesDir = join(dir, 'themes')

  /** When config.toml and the newest theme file last changed. */
  const stamp = (): string => {
    const mtime = (p: string) => {
      try {
        return statSync(p).mtimeMs
      } catch {
        return 0
      }
    }
    let newest = mtime(themesDir)
    try {
      for (const f of readdirSync(themesDir)) newest = Math.max(newest, mtime(join(themesDir, f)))
    } catch {
      // No themes folder.
    }
    return `${mtime(configPath)}:${newest}`
  }
  /** The files as last applied: a change is applied again only if they've changed since. */
  let applied = ''

  return {
    /** The settings in config.toml (written from the template the first time), or why they can't
     * be read. */
    readConfig(): Config | Said {
      try {
        if (!existsSync(configPath)) {
          mkdirSync(dir, { recursive: true })
          const first = existsSync('/Applications/Pico Legacy.app') ? 'alt+shift+space' : 'alt+space'
          writeFileSync(configPath, template(first))
        }
        applied = stamp()
        return parse(readFileSync(configPath, 'utf8'))
      } catch (e) {
        return sayError(e)
      }
    },

    /** The built-in themes and yours, with what's wrong with yours. */
    readThemes() {
      let files: { name: string; text: string }[] = []
      try {
        files = readdirSync(themesDir)
          .filter((f) => f.endsWith('.toml'))
          .map((f) => ({ name: f.slice(0, -5), text: readFileSync(join(themesDir, f), 'utf8') }))
      } catch {
        // No themes folder: the built-in themes only.
      }
      return withFiles(files)
    },

    /** Write `setting` into config.toml, keeping everything else as written: null, or why not
     * (in `t`'s words). A file Pico could read stays one it can. */
    write(setting: Setting, t: Messages): string | null {
      const text = existsSync(configPath) ? readFileSync(configPath, 'utf8') : ''
      const next = set(text, setting)
      if (next === text) return null
      const unreadable = (toml: string) => {
        try {
          parse(toml)
          return null
        } catch (e) {
          return e
        }
      }
      const broken = unreadable(text) === null ? unreadable(next) : null
      if (broken !== null) return sayError(broken)(t)
      const tmp = `${configPath}.tmp`
      writeFileSync(tmp, next)
      renameSync(tmp, configPath)
      return null
    },

    /** Call `changed` whenever config.toml or a theme changes (by Settings or by hand). */
    watch(changed: () => void): FSWatcher | null {
      let soon: NodeJS.Timeout | undefined
      const look = () => {
        const now = stamp()
        if (now === applied) return
        applied = now
        changed()
      }
      try {
        // The folder, not the file: editors (and Settings) save by renaming a new file over it.
        return watch(dir, { recursive: true }, (_, name) => {
          if (name !== 'config.toml' && !name?.startsWith('themes')) return
          clearTimeout(soon)
          soon = setTimeout(look, 50)
        })
      } catch (e) {
        console.warn(`config.toml isn't watched: ${String(e)}`)
        return null
      }
    },
  }
}
