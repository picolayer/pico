// The camera Pico's camera button opens: photos and videos (up to a minute), the rear
// camera. The same in the app and in `PicoCamera` (on the lock screen), as Apple asks. Apple's
// picker handles the Camera Control and the volume buttons (`AVCaptureEventInteraction`), which
// keeps the lock screen's camera running. Over it, Pico's look, so it's plainly Pico's input and
// not the Camera app: Pico and "what you take goes to Pico" at the top, and a scanner's corners
// around the viewfinder, in your accent.

import Observation
import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// The camera as a view (the lock screen's, `PicoCamera`).
struct CaptureCamera: UIViewControllerRepresentable {
    /// The accent's shade Pico is drawn in.
    var colour: UInt32 = CameraLook.teal
    /// What was taken (nil: cancelled). Called before the picker lets go of a video's file, so
    /// keep it then (`Captured.keep`).
    let took: @MainActor (Captured?) -> Void

    func makeUIViewController(context: Context) -> UIImagePickerController {
        context.coordinator.picker(colour: colour)
    }

    func updateUIViewController(_ controller: UIImagePickerController, context: Context) {
        context.coordinator.look.colour = colour
    }

    func makeCoordinator() -> CapturePicker { CapturePicker(took: took) }
}

/// Apple's camera, set up for Pico with its look over it, and what it hands back.
@MainActor
final class CapturePicker: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
    let took: @MainActor (Captured?) -> Void
    let look = CameraLook()
    /// Pico's look over the camera, kept while it shows.
    private var overlay: UIHostingController<CameraOverlay>?

    init(took: @escaping @MainActor (Captured?) -> Void) {
        self.took = took
    }

    /// The camera, handing back to this.
    func picker(colour: UInt32) -> UIImagePickerController {
        look.colour = colour
        let picker = UIImagePickerController()
        picker.sourceType = .camera
        picker.mediaTypes = [UTType.image.identifier, UTType.movie.identifier]
        picker.cameraDevice = .rear
        // Up to a minute keeps it under what the Mac takes (100 MB).
        picker.videoQuality = .typeHigh
        picker.videoMaximumDuration = 60
        picker.delegate = self
        let overlay = UIHostingController(rootView: CameraOverlay(look: look))
        overlay.view.backgroundColor = .clear
        overlay.view.isUserInteractionEnabled = false
        overlay.view.frame = picker.view.bounds
        overlay.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        picker.cameraOverlayView = overlay.view
        self.overlay = overlay
        return picker
    }

    func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
        if let movie = info[.mediaURL] as? URL {
            took(.video(movie))
        } else if let image = info[.originalImage] as? UIImage, let jpeg = image.jpegData(compressionQuality: 0.85) {
            took(.photo(jpeg))
        } else {
            took(nil)
        }
    }

    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
        took(nil)
    }
}

/// What Pico's look over the camera is drawn in.
@MainActor
@Observable
final class CameraLook {
    /// Pico's own teal, until the app says your accent.
    static let teal: UInt32 = 0x00F0C8
    var colour: UInt32 = teal
}

/// Pico's look over the camera: Pico and what this is at the top, a scanner's corners around the
/// viewfinder. Clear of Apple's controls (the flash and mode at the top, the shutter at the
/// bottom), and never in the way of a touch.
struct CameraOverlay: View {
    let look: CameraLook

    var body: some View {
        GeometryReader { g in
            let top = g.safeAreaInsets.top
            let bottom = g.safeAreaInsets.bottom
            let accent = Color(hex: look.colour)
            ZStack(alignment: .top) {
                ScannerCorners()
                    .stroke(accent, style: StrokeStyle(lineWidth: 4, lineCap: .round, lineJoin: .round))
                    .shadow(color: accent.opacity(0.6), radius: 6)
                    .padding(.horizontal, 22)
                    .padding(.top, top + 112)
                    .padding(.bottom, bottom + 190)
                HStack(spacing: 10) {
                    PicoView(pose: .idle, colour: look.colour, spin: 0)
                        .frame(width: 30, height: 30)
                    VStack(alignment: .leading, spacing: 1) {
                        Text("Pico Camera")
                            .font(.subheadline.weight(.semibold))
                        Text("What you take goes to Pico")
                            .font(.caption)
                            .foregroundStyle(.white.opacity(0.75))
                    }
                }
                .foregroundStyle(.white)
                .padding(.leading, 10)
                .padding(.trailing, 16)
                .padding(.vertical, 7)
                .background(.black.opacity(0.6), in: Capsule())
                .overlay(Capsule().stroke(accent.opacity(0.8), lineWidth: 1))
                .padding(.top, top + 56)
            }
            .frame(width: g.size.width, height: g.size.height + top + bottom)
            .offset(y: -top)
        }
        .allowsHitTesting(false)
        .accessibilityElement(children: .combine)
        .accessibilityLabel("Pico Camera: what you take goes to Pico")
    }
}

/// A viewfinder's four corners, as a scanner draws them.
struct ScannerCorners: Shape {
    func path(in rect: CGRect) -> Path {
        let arm = min(rect.width, rect.height) * 0.12
        let r: CGFloat = 14
        var p = Path()
        // Top left, top right, bottom right, bottom left: each an arm, a rounded turn, an arm.
        for (corner, dx, dy) in [
            (CGPoint(x: rect.minX, y: rect.minY), 1.0, 1.0),
            (CGPoint(x: rect.maxX, y: rect.minY), -1.0, 1.0),
            (CGPoint(x: rect.maxX, y: rect.maxY), -1.0, -1.0),
            (CGPoint(x: rect.minX, y: rect.maxY), 1.0, -1.0),
        ] {
            p.move(to: CGPoint(x: corner.x, y: corner.y + dy * arm))
            p.addLine(to: CGPoint(x: corner.x, y: corner.y + dy * r))
            p.addQuadCurve(to: CGPoint(x: corner.x + dx * r, y: corner.y), control: corner)
            p.addLine(to: CGPoint(x: corner.x + dx * arm, y: corner.y))
        }
        return p
    }
}
