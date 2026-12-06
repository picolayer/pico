// Draws the Mac app's Dock icons, one for each style (Settings → Appearance → App icon) in each
// accent: the face on macOS's 824 grid (100 px margins on 1024) with its corners, its edge, and
// the neon ring with its glow (as in icons/icon.svg). The app swaps the Dock's icon to the one
// chosen while it runs (`set_dock_icon`); the bundle's own icon stays icon.icns.
// Run: swift ui/scripts/dock-icons.swift ui/src-tauri/icons/styles
import AppKit
import CoreImage

let out = URL(fileURLWithPath: CommandLine.arguments.dropFirst().first ?? ".")
try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
let size = 512
let canvas = CGFloat(size)
let space = CGColorSpace(name: CGColorSpace.sRGB)!

func rgb(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255,
            blue: CGFloat(hex & 0xff) / 255, alpha: alpha)
}

/// A look: its face, top to bottom; its edge, top to bottom; and which shade of the accent its
/// ring takes (the dark theme's, bright, on a dark face; the light theme's on a light one).
struct Style {
    let name: String
    let face: [(UInt32, CGFloat)]
    let edge: [(UInt32, CGFloat, CGFloat)]
    let darkRing: Bool
}

let styles = [
    // Zed's way: grey at the top, falling to black, so it reads whole on a dark Dock.
    Style(name: "graphite",
          face: [(0x5a5d66, 0), (0x24262b, 0.45), (0x0b0b0d, 0.8), (0x050506, 1)],
          edge: [(0xffffff, 0.32, 0), (0xffffff, 0.1, 0.5), (0xffffff, 0.04, 1)],
          darkRing: true),
    // The icon as shipped: black, like the island.
    Style(name: "black",
          face: [(0x15161b, 0), (0x060607, 0.5), (0x000000, 1)],
          edge: [(0xffffff, 0.22, 0), (0xffffff, 0.1, 0.45), (0xffffff, 0.05, 1)],
          darkRing: true),
    // White, for a light Dock.
    Style(name: "light",
          face: [(0xffffff, 0), (0xf1f2f5, 0.6), (0xe3e5ea, 1)],
          edge: [(0x000000, 0.08, 0), (0x000000, 0.1, 0.6), (0x000000, 0.16, 1)],
          darkRing: false),
]

/// The accents (ui/src/lib/pico.svelte.ts `ACCENTS`): the dark theme's shade, then the light one's.
let accents: [(String, UInt32, UInt32)] = [
    ("teal", 0x00f0c8, 0x0e9682),
    ("blue", 0x4db8ff, 0x2563d6),
    ("violet", 0xa78bfa, 0x6d4fd8),
    ("pink", 0xff5cc8, 0xc4258f),
    ("orange", 0xffa84d, 0xc26a00),
    ("lime", 0xb8f548, 0x4d7c0f),
]

/// The 1024 design, at `size`.
let k = canvas / 1024

func draw(_ style: Style, ring ringColor: CGColor) -> CGImage {
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    // Core Graphics counts up from the bottom: the top of the face is at the high y.
    let faceRect = CGRect(x: 100 * k, y: 100 * k, width: 824 * k, height: 824 * k)
    let face = CGPath(roundedRect: faceRect, cornerWidth: 185 * k, cornerHeight: 185 * k, transform: nil)

    ctx.saveGState()
    ctx.addPath(face)
    ctx.clip()
    let faceGradient = CGGradient(colorsSpace: space, colors: style.face.map { rgb($0.0) } as CFArray,
                                  locations: style.face.map(\.1))!
    ctx.drawLinearGradient(faceGradient, start: CGPoint(x: 0, y: faceRect.maxY), end: CGPoint(x: 0, y: faceRect.minY),
                           options: [])
    ctx.restoreGState()

    // The edge: a hairline that follows the face, lighter at the top.
    let edgeRect = faceRect.insetBy(dx: 1.5 * k, dy: 1.5 * k)
    let edge = CGPath(roundedRect: edgeRect, cornerWidth: 184 * k, cornerHeight: 184 * k, transform: nil)
    ctx.saveGState()
    ctx.addPath(edge)
    ctx.setLineWidth(3 * k)
    ctx.replacePathWithStrokedPath()
    ctx.clip()
    let edgeGradient = CGGradient(colorsSpace: space, colors: style.edge.map { rgb($0.0, $0.1) } as CFArray,
                                  locations: style.edge.map(\.2))!
    ctx.drawLinearGradient(edgeGradient, start: CGPoint(x: 0, y: faceRect.maxY), end: CGPoint(x: 0, y: faceRect.minY),
                           options: [])
    ctx.restoreGState()

    // The ring (r 210, stroke 92), on a blurred copy of itself.
    let radius = 210 * k, width = 92 * k
    let ring = CGMutablePath()
    ring.addEllipse(in: CGRect(x: canvas / 2 - radius, y: canvas / 2 - radius, width: radius * 2, height: radius * 2))
    let glowCtx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    glowCtx.setStrokeColor(ringColor)
    glowCtx.setLineWidth(width)
    glowCtx.addPath(ring)
    glowCtx.strokePath()
    let all = CGRect(x: 0, y: 0, width: canvas, height: canvas)
    let glow = CIImage(cgImage: glowCtx.makeImage()!).applyingGaussianBlur(sigma: 22 * k).cropped(to: all)
    if let blurred = CIContext().createCGImage(glow, from: all) {
        ctx.saveGState()
        ctx.addPath(face)
        ctx.clip()
        ctx.setAlpha(style.darkRing ? 0.55 : 0.3)
        ctx.draw(blurred, in: all)
        ctx.restoreGState()
    }
    ctx.setStrokeColor(ringColor)
    ctx.setLineWidth(width)
    ctx.addPath(ring)
    ctx.strokePath()
    return ctx.makeImage()!
}

func save(_ image: CGImage, _ name: String) throws {
    let rep = NSBitmapImageRep(cgImage: image)
    try rep.representation(using: .png, properties: [:])!.write(to: out.appendingPathComponent(name))
}

for style in styles {
    for (accent, dark, light) in accents where !(style.name == "black" && accent == "teal") {
        // Black and teal is the app's own icon (icons/icon.svg).
        try save(draw(style, ring: rgb(style.darkRing ? dark : light)), "\(style.name)-\(accent).png")
    }
}
print("\(styles.count * accents.count - 1) icons written to \(out.path)")
