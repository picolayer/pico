// What Electron can't do on macOS, done by calling the system directly (koffi): the island's
// window kept where it is when you switch desktops and in Mission Control, whether Mission
// Control is up, and how many clicks there have been. The previous Pico made the same calls (SkyLight's are
// private, as notch apps use them). Each does nothing if the system won't (none is essential),
// and nothing at all in tests.

import koffi from 'koffi'

interface Native {
  /** Window `number` (CGWindowID) in a space of its own above every desktop: switching desktops
   * slides them, not it. */
  pin(number: number): void
  /** The NSWindow whose content view is `view`: unmoved by Mission Control, and left out of ⌘`. */
  stationary(view: bigint): void
  /** Mission Control is up (macOS showing your desktops): its shield over the screen, or the bar
   * of desktops along the top, is on screen. By name where macOS tells it, else by owner, level
   * and spanning a screen `width` wide (as the previous Pico looked for it, on macOS 27). */
  missionControl(width: number): boolean
  /** How many times a mouse button has gone down since macOS started, anywhere on screen. */
  presses(): number
}

let native: Native | null | undefined

function load(): Native | null {
  const objc = koffi.load('/usr/lib/libobjc.A.dylib')
  const cls = objc.func('void* objc_getClass(const char*)')
  const sel = objc.func('void* sel_registerName(const char*)')
  // objc_msgSend called with each signature it's used with here (arm64 needs the exact one).
  const send = objc.func('objc_msgSend', 'void*', ['void*', 'void*'])
  const sendU64 = objc.func('objc_msgSend', 'void*', ['void*', 'void*', 'uint64'])
  const sendObject = objc.func('objc_msgSend', 'void*', ['void*', 'void*', 'void*'])
  const sendAt = objc.func('objc_msgSend', 'uint64', ['uint64', 'void*'])
  const sendAtU64 = objc.func('objc_msgSend', 'void', ['uint64', 'void*', 'uint64'])
  const sendText = objc.func('objc_msgSend', 'void*', ['void*', 'void*', 'const char*'])
  const sendIndex = objc.func('objc_msgSend', 'void*', ['void*', 'void*', 'uint64'])
  const sendCount = objc.func('objc_msgSend', 'uint64', ['void*', 'void*'])
  const sendInteger = objc.func('objc_msgSend', 'int64', ['void*', 'void*'])
  const sendDouble = objc.func('objc_msgSend', 'double', ['void*', 'void*'])
  const sendString = objc.func('objc_msgSend', 'const char*', ['void*', 'void*'])
  const cg = koffi.load('/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics')
  const windowList = cg.func('void* CGWindowListCopyWindowInfo(uint32, uint32)')
  const counter = cg.func('uint32 CGEventSourceCounterForEventType(int32, uint32)')
  // kCGEventSourceStateCombinedSessionState; kCGEventLeftMouseDown, RightMouseDown, OtherMouseDown.
  const COMBINED = 0
  const BUTTONS_DOWN = [1, 3, 25]
  const cf = koffi.load('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation')
  const release = cf.func('void CFRelease(void*)')
  // Kept for good (retained): made once, used on every look.
  const text = (s: string) => send(sendText(cls('NSString'), sel('stringWithUTF8String:'), s), sel('retain'))
  const keys = {
    owner: text('kCGWindowOwnerName'),
    name: text('kCGWindowName'),
    layer: text('kCGWindowLayer'),
    bounds: text('kCGWindowBounds'),
    width: text('Width'),
  }
  const get = (dict: unknown, key: unknown) => sendObject(dict, sel('objectForKey:'), key)
  // Mission Control's own windows, WindowManager's: its shield, and the bar of desktops.
  const SHIELD = 19
  const SPACES_BAR = 14

  const sky = koffi.load('/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight')
  const connection = sky.func('int CGSMainConnectionID()')
  const createSpace = sky.func('uint64 CGSSpaceCreate(int, int, void*)')
  const setLevel = sky.func('void CGSSpaceSetAbsoluteLevel(int, uint64, int)')
  const showSpaces = sky.func('void CGSShowSpaces(int, void*)')
  const addToSpaces = sky.func('void CGSAddWindowsToSpaces(int, void*, void*)')

  /** [NSArray arrayWithObject:[NSNumber numberWithUnsignedLongLong:n]]: SkyLight takes CFArrays
   * of CFNumbers, which these are (toll-free bridged). */
  const oneNumber = (n: number | bigint) =>
    sendObject(
      cls('NSArray'),
      sel('arrayWithObject:'),
      sendU64(cls('NSNumber'), sel('numberWithUnsignedLongLong:'), BigInt(n)),
    )

  let space: bigint | null = null
  return {
    pin: (number) => {
      const cid = connection()
      if (space === null) {
        space = BigInt(createSpace(cid, 1, null))
        if (space === 0n) throw new Error("SkyLight didn't make a space")
        // Above every other space, and shown on all of them.
        setLevel(cid, space, 2 ** 31 - 1)
        showSpaces(cid, oneNumber(space))
      }
      addToSpaces(cid, oneNumber(number), oneNumber(space))
    },
    missionControl: (width) => {
      // kCGWindowListOptionOnScreenOnly: an NSArray of NSDictionaries (toll-free), ours to release.
      const list = windowList(1, 0)
      if (!list) return false
      try {
        const n = Number(sendCount(list, sel('count')))
        for (let i = 0; i < n; i++) {
          const w = sendIndex(list, sel('objectAtIndex:'), BigInt(i))
          const owner = get(w, keys.owner)
          if (!owner || sendString(owner, sel('UTF8String')) !== 'WindowManager') continue
          const name = get(w, keys.name)
          const named = name ? sendString(name, sel('UTF8String')) : null
          if (named === 'ExposeShieldWindow' || named === 'Spaces Bar') return true
          const layer = get(w, keys.layer)
          const bounds = get(w, keys.bounds)
          const across = bounds ? get(bounds, keys.width) : null
          const level = layer ? Number(sendInteger(layer, sel('integerValue'))) : 0
          if (
            (level === SHIELD || level === SPACES_BAR) &&
            across &&
            sendDouble(across, sel('doubleValue')) >= width - 1
          ) {
            return true
          }
        }
        return false
      } finally {
        release(list)
      }
    },
    presses: () => BUTTONS_DOWN.reduce((n, type) => n + Number(counter(COMBINED, type)), 0),
    stationary: (view) => {
      const window = sendAt(view, sel('window'))
      // NSWindowCollectionBehaviorStationary | NSWindowCollectionBehaviorIgnoresCycle.
      const behaviour = sendAt(window, sel('collectionBehavior'))
      sendAtU64(window, sel('setCollectionBehavior:'), BigInt(behaviour) | (1n << 4n) | (1n << 6n))
    },
  }
}

/** The calls, loaded once; null where they can't be. */
function mac(): Native | null {
  if (native === undefined) {
    try {
      native = load()
    } catch (e) {
      console.warn(`can't call macOS directly: ${String(e)}`)
      native = null
    }
  }
  return native
}

function attempt(what: string, f: (n: Native) => void): void {
  const n = mac()
  if (!n) return
  try {
    f(n)
  } catch (e) {
    console.warn(`${what}: ${String(e)}`)
  }
}

/** Mission Control is up on a screen `width` points wide (false if that can't be told). */
export function missionControl(width: number): boolean {
  let up = false
  attempt('Mission Control', (n) => {
    up = n.missionControl(width)
  })
  return up
}

/** How many times a mouse button has gone down since macOS started (0 if that can't be told). It
 * goes up with every click anywhere, however quick, so looking now and then tells whether there was
 * one in between. */
export function presses(): number {
  let n = 0
  attempt('clicks', (m) => {
    n = m.presses()
  })
  return n
}

/** Keep window `w`'s place at the top of the screen whatever desktop you're on: its own space,
 * stationary. `mediaSourceId` is Electron's "window:<CGWindowID>:0"; `handle`, its NSView. */
export function stayPut(mediaSourceId: string, handle: Buffer): void {
  const number = Number(/^window:(\d+):/.exec(mediaSourceId)?.[1] ?? 0)
  if (number > 0) attempt('a space of its own', (n) => n.pin(number))
  attempt('stationary', (n) => n.stationary(handle.readBigUInt64LE(0)))
}
