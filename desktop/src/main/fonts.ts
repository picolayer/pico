// The font families on this Mac, for the font picker: macOS's own list, by name, in milliseconds.
// (Chromium's `queryLocalFonts` reads every font there is, at the lowest priority: seconds on a busy
// Mac, and Pico couldn't quit meanwhile.)

import koffi from 'koffi'

const UTF8 = 0x08000100
/** Longer than any font's name, in bytes. */
const LONGEST = 1024

let ask: (() => string[]) | undefined

function load(): () => string[] {
  const text = koffi.load('/System/Library/Frameworks/CoreText.framework/CoreText')
  const families = text.func('void* CTFontManagerCopyAvailableFontFamilyNames()')
  const core = koffi.load('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation')
  const count = core.func('long CFArrayGetCount(void*)')
  const at = core.func('void* CFArrayGetValueAtIndex(void*, long)')
  const read = core.func('bool CFStringGetCString(void*, _Out_ uint8_t*, long, uint32_t)')
  const release = core.func('void CFRelease(void*)')
  return () => {
    const list: unknown = families()
    const names: string[] = []
    const name = Buffer.alloc(LONGEST)
    for (let i = 0; i < count(list); i++) {
      if (read(at(list, i), name, LONGEST, UTF8)) names.push(name.toString('utf8', 0, name.indexOf(0)))
    }
    release(list)
    return names
  }
}

/** The families as they are now, sorted, without the system's hidden ones (".SF NS"). */
export function fontFamilies(): string[] {
  ask ??= load()
  return ask()
    .filter((name) => !name.startsWith('.'))
    .sort((a, b) => a.localeCompare(b))
}
