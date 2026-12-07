// Draws the iPhone app's icon from the desktop icon's design (ui/src-tauri/icons/icon.svg): black,
// with Pico's neon ring. iOS masks and lights it, so it's full bleed and square here.
// Run: swift scripts/icon.swift Pico/Assets.xcassets/AppIcon.appiconset
//
// With `--alternates Pico/Assets.xcassets`, the icons Settings → Appearance → App icon offers
// (as the Mac's Dock icons, ui/scripts/dock-icons.swift): Graphite, Black and Light, each with the
// ring in every accent, as `AppIcon-<look>-<accent>.appiconset` (black and teal is the app's own).
import AppKit
import CoreImage

let out = URL(fileURLWithPath: CommandLine.arguments.dropFirst().first ?? ".")
let size = 1024
let teal = CGColor(srgbRed: 0, green: 0xf0 / 255, blue: 0xc8 / 255, alpha: 1)

enum Look { case light, dark, tinted }

func draw(_ look: Look) -> CGImage {
    let space = CGColorSpace(name: CGColorSpace.sRGB)!
    // Opaque except the dark one, which is just the ring (App Store icons have no alpha).
    let alpha: CGImageAlphaInfo = look == .dark ? .premultipliedLast : .noneSkipLast
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                        bitmapInfo: alpha.rawValue)!
    let s = CGFloat(size)
    switch look {
    case .light:
        // The desktop icon's face: near-black at the top to black.
        let face = CGGradient(colorsSpace: space, colors: [
            CGColor(srgbRed: 0x15 / 255, green: 0x16 / 255, blue: 0x1b / 255, alpha: 1),
            CGColor(srgbRed: 0x06 / 255, green: 0x06 / 255, blue: 0x07 / 255, alpha: 1),
            CGColor(srgbRed: 0, green: 0, blue: 0, alpha: 1),
        ] as CFArray, locations: [0, 0.5, 1])!
        ctx.drawLinearGradient(face, start: CGPoint(x: 0, y: s), end: CGPoint(x: 0, y: 0), options: [])
    case .dark:
        // iOS puts its own dark backdrop behind a dark icon: just the ring.
        break
    case .tinted:
        ctx.setFillColor(CGColor(gray: 0, alpha: 1))
        ctx.fill(CGRect(x: 0, y: 0, width: s, height: s))
    }
    // The ring: as on the Mac (r 210, stroke 92 on its 824 face), scaled to the full square.
    let scale = s / 824
    let radius = 210 * scale, width = 92 * scale
    let color = look == .tinted ? CGColor(gray: 1, alpha: 1) : teal
    let ring = CGMutablePath()
    ring.addEllipse(in: CGRect(x: s / 2 - radius, y: s / 2 - radius, width: radius * 2, height: radius * 2))

    // The glow: the ring, blurred, under the ring.
    let glowCtx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    glowCtx.setStrokeColor(color)
    glowCtx.setLineWidth(width)
    glowCtx.addPath(ring)
    glowCtx.strokePath()
    let glow = CIImage(cgImage: glowCtx.makeImage()!)
        .applyingGaussianBlur(sigma: 22 * scale)
        .cropped(to: CGRect(x: 0, y: 0, width: s, height: s))
    let ci = CIContext()
    if look != .tinted, let blurred = ci.createCGImage(glow, from: CGRect(x: 0, y: 0, width: s, height: s)) {
        ctx.setAlpha(0.55)
        ctx.draw(blurred, in: CGRect(x: 0, y: 0, width: s, height: s))
        ctx.setAlpha(1)
    }
    ctx.setStrokeColor(color)
    ctx.setLineWidth(width)
    ctx.addPath(ring)
    ctx.strokePath()
    return ctx.makeImage()!
}

func save(_ image: CGImage, _ name: String) throws {
    let rep = NSBitmapImageRep(cgImage: image)
    try rep.representation(using: .png, properties: [:])!.write(to: out.appendingPathComponent(name))
}

func rgb(_ hex: UInt32) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255, blue: CGFloat(hex & 0xff) / 255, alpha: 1)
}

/// A look's face, top to bottom, and whether its ring takes the accent's dark-theme shade.
let faces: [(name: String, face: [(UInt32, CGFloat)], darkRing: Bool)] = [
    ("graphite", [(0x5a5d66, 0), (0x24262b, 0.45), (0x0b0b0d, 0.8), (0x050506, 1)], true),
    ("black", [(0x15161b, 0), (0x060607, 0.5), (0x000000, 1)], true),
    ("light", [(0xffffff, 0), (0xf1f2f5, 0.6), (0xe3e5ea, 1)], false),
]

/// The accents (ui/src/lib/pico.svelte.ts `ACCENTS`): the dark theme's shade, then the light one's.
let accents: [(String, UInt32, UInt32)] = [
    ("teal", 0x00f0c8, 0x0e9682), ("blue", 0x4db8ff, 0x2563d6), ("violet", 0xa78bfa, 0x6d4fd8),
    ("pink", 0xff5cc8, 0xc4258f), ("orange", 0xffa84d, 0xc26a00), ("lime", 0xb8f548, 0x4d7c0f),
]

/// One look in one accent: its face, full bleed, and the ring with its glow.
func alternate(face: [(UInt32, CGFloat)], ring color: CGColor, glow alpha: CGFloat) -> CGImage {
    let space = CGColorSpace(name: CGColorSpace.sRGB)!
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                        bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
    let s = CGFloat(size)
    let gradient = CGGradient(colorsSpace: space, colors: face.map { rgb($0.0) } as CFArray, locations: face.map(\.1))!
    ctx.drawLinearGradient(gradient, start: CGPoint(x: 0, y: s), end: CGPoint(x: 0, y: 0), options: [])
    let scale = s / 824
    let radius = 210 * scale, width = 92 * scale
    let ring = CGMutablePath()
    ring.addEllipse(in: CGRect(x: s / 2 - radius, y: s / 2 - radius, width: radius * 2, height: radius * 2))
    let glowCtx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    glowCtx.setStrokeColor(color)
    glowCtx.setLineWidth(width)
    glowCtx.addPath(ring)
    glowCtx.strokePath()
    let all = CGRect(x: 0, y: 0, width: s, height: s)
    let glow = CIImage(cgImage: glowCtx.makeImage()!).applyingGaussianBlur(sigma: 22 * scale).cropped(to: all)
    if let blurred = CIContext().createCGImage(glow, from: all) {
        ctx.setAlpha(alpha)
        ctx.draw(blurred, in: all)
        ctx.setAlpha(1)
    }
    ctx.setStrokeColor(color)
    ctx.setLineWidth(width)
    ctx.addPath(ring)
    ctx.strokePath()
    return ctx.makeImage()!
}

if CommandLine.arguments.contains("--alternates") {
    let catalog = URL(fileURLWithPath: CommandLine.arguments.last ?? ".")
    var n = 0
    for look in faces {
        for (accent, dark, light) in accents where !(look.name == "black" && accent == "teal") {
            let set = catalog.appendingPathComponent("AppIcon-\(look.name)-\(accent).appiconset")
            try FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
            let image = alternate(face: look.face, ring: rgb(look.darkRing ? dark : light), glow: look.darkRing ? 0.55 : 0.3)
            let rep = NSBitmapImageRep(cgImage: image)
            try rep.representation(using: .png, properties: [:])!.write(to: set.appendingPathComponent("icon.png"))
            let contents = #"{"images":[{"filename":"icon.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}"#
            try contents.write(to: set.appendingPathComponent("Contents.json"), atomically: true, encoding: .utf8)
            n += 1
        }
    }
    print("\(n) alternate icons written to \(catalog.path)")
} else {
    try save(draw(.light), "icon.png")
    try save(draw(.dark), "icon-dark.png")
    try save(draw(.tinted), "icon-tinted.png")
    print("icons written to \(out.path)")
}
