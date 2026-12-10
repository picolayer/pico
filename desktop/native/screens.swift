// pico-screens: each screen's frame and its notch, as JSON on one line. Electron can't see the
// notch, and the island opens out of it; macOS says where it is (the safe area, and the menu
// bar's room either side of it).
//
// [{"x":0,"y":0,"width":1728,"height":1117,"notch":{"x":771.5,"width":185,"height":32}}]
//
// Frames are in points, from the top left of the main screen, as Electron's displays are; the
// notch is from its screen's left edge, and null where there's none.

import AppKit

struct Notch: Encodable {
    let x: Double
    let width: Double
    let height: Double
}

struct Screen: Encodable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double
    let notch: Notch?
}

func notch(of screen: NSScreen) -> Notch? {
    guard #available(macOS 12, *), screen.safeAreaInsets.top > 0,
        let left = screen.auxiliaryTopLeftArea, let right = screen.auxiliaryTopRightArea
    else { return nil }
    let frame = screen.frame
    return Notch(x: left.maxX - frame.minX, width: right.minX - left.maxX, height: screen.safeAreaInsets.top)
}

// macOS measures up from the bottom of the main screen; Electron down from its top.
let top = NSScreen.screens.first?.frame.maxY ?? 0
let screens = NSScreen.screens.map { s in
    Screen(
        x: s.frame.minX, y: top - s.frame.maxY, width: s.frame.width, height: s.frame.height,
        notch: notch(of: s))
}
FileHandle.standardOutput.write(try JSONEncoder().encode(screens))
FileHandle.standardOutput.write(Data("\n".utf8))
