// What Electron can't do on macOS, done by calling the system directly (koffi): a tap on the
// trackpad, and the island's window kept where it is when you switch desktops and in Mission
// Control. The previous Pico made the same calls (SkyLight's are private, as notch apps use them).
// Each does nothing if the system won't (none is essential), and nothing at all in tests.

import koffi from 'koffi'

interface Native {
  /** A tap on the trackpad, as macOS gives when something snaps into place. */
  tap(): void
  /** Window `number` (CGWindowID) in a space of its own above every desktop: switching desktops
   * slides them, not it. */
  pin(number: number): void
  /** The NSWindow whose content view is `view`: unmoved by Mission Control, and left out of ⌘`. */
  stationary(view: bigint): void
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
  const sendTap = objc.func('objc_msgSend', 'void', ['void*', 'void*', 'int64', 'uint64'])
  const sendAt = objc.func('objc_msgSend', 'uint64', ['uint64', 'void*'])
  const sendAtU64 = objc.func('objc_msgSend', 'void', ['uint64', 'void*', 'uint64'])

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
    tap: () => {
      const performer = send(cls('NSHapticFeedbackManager'), sel('defaultPerformer'))
      // NSHapticFeedbackPatternGeneric, NSHapticFeedbackPerformanceTimeNow.
      sendTap(performer, sel('performFeedbackPattern:performanceTime:'), 0, 1)
    },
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

export const tap = () => attempt('tap', (n) => n.tap())

/** Keep window `w`'s place at the top of the screen whatever desktop you're on: its own space,
 * stationary. `mediaSourceId` is Electron's "window:<CGWindowID>:0"; `handle`, its NSView. */
export function stayPut(mediaSourceId: string, handle: Buffer): void {
  const number = Number(/^window:(\d+):/.exec(mediaSourceId)?.[1] ?? 0)
  if (number > 0) attempt('a space of its own', (n) => n.pin(number))
  attempt('stationary', (n) => n.stationary(handle.readBigUInt64LE(0)))
}
