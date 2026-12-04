// Draws the iPhone app's icon from the desktop icon's design (ui/src-tauri/icons/icon.svg): black,
// with monism's neon ring. iOS masks and lights it, so it's full bleed and square here.
// Run: swift scripts/icon.swift Monism/Assets.xcassets/AppIcon.appiconset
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

try save(draw(.light), "icon.png")
try save(draw(.dark), "icon-dark.png")
try save(draw(.tinted), "icon-tinted.png")
print("icons written to \(out.path)")
