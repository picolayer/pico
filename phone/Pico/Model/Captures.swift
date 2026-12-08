// What Pico's camera took on the lock screen (`PicoCamera`), waiting in its session folders (the
// system moves each into the app's container when the camera closes) until it reaches the Mac:
// `AppModel.sendCaptures` attaches it to the prompt, ready for a note, and lets the folder go once
// it's uploaded.

import AVFoundation
import Foundation
import LockedCameraCapture
import UIKit

@MainActor
enum Captures {
    /// Session folders not sent yet.
    private(set) static var waiting: [URL] = []
    /// When Pico was last opened from the lock screen's camera (with what it took). iOS runs the
    /// camera's intent in the app then too; the app's own camera mustn't come up over it.
    static var openedFromCamera: Date?

    /// Whether Pico was just opened from the lock screen's camera.
    static var justOpened: Bool {
        openedFromCamera.map { Date.now.timeIntervalSince($0) < 5 } ?? false
    }
    private static var following = false

    /// Follows the folders as the camera leaves them, for as long as the app runs; `changed` runs
    /// on each change (the first: what was already waiting).
    static func follow(_ changed: @escaping @MainActor () async -> Void) {
        guard !following else { return }
        following = true
        Task { @MainActor in
            for await update in LockedCameraCaptureManager.shared.sessionContentUpdates {
                switch update {
                case .initial(let folders): waiting = folders
                case .added(let folder): if !waiting.contains(folder) { waiting.append(folder) }
                case .removed(let folder): waiting.removeAll { $0 == folder }
                @unknown default: break
                }
                await changed()
            }
        }
    }

    /// Done with a session's folder: the system deletes it.
    static func sent(_ folder: URL) async {
        waiting.removeAll { $0 == folder }
        try? await LockedCameraCaptureManager.shared.invalidateSessionContent(at: folder)
    }
}

extension Captured {
    /// A small picture of a video's first frame, for the prompt.
    static func thumbnail(ofVideo file: URL) async -> Data? {
        let generator = AVAssetImageGenerator(asset: AVURLAsset(url: file))
        generator.appliesPreferredTrackTransform = true
        generator.maximumSize = CGSize(width: 360, height: 360)
        guard let (frame, _) = try? await generator.image(at: .zero) else { return nil }
        return UIImage(cgImage: frame).thumbnail()
    }
}
