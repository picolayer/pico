// Pico's camera on a locked iPhone: what Camera Control, or the Pico Camera control on the Lock
// Screen or in Control Center, opens without unlocking. It can't reach the Mac (there's no
// network here) or read the app's data, so it takes the photo, keeps it where the app picks it
// up, and asks you to unlock to say what it's about and send it.

import ExtensionKit
import LockedCameraCapture
import SwiftUI
import UIKit

@main
struct PicoCapture: @MainActor LockedCameraCaptureExtension {
    var body: some LockedCameraCaptureExtensionScene {
        LockedCameraCaptureUIScene { session in
            CaptureView(session: session)
        }
    }
}

struct CaptureView: View {
    let session: LockedCameraCaptureSession
    /// Photos kept so far: each one starts a fresh viewfinder.
    @State private var kept = 0
    /// What happened to the last one, when it didn't go to the app.
    @State private var note: String?

    var body: some View {
        CameraPicker(taken: keep)
            .id(kept)
            .ignoresSafeArea()
            .overlay(alignment: .top) {
                if let note {
                    Text(note)
                        .font(.subheadline.weight(.medium))
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 16)
                        .padding(.vertical, 10)
                        .glassEffect(in: .capsule)
                        .padding(.top, 12)
                        .padding(.horizontal, 20)
                }
            }
    }

    private func keep(_ image: UIImage) {
        guard let jpeg = image.photoJPEG() else { return }
        let folder = session.sessionContentURL
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            try jpeg.write(to: folder.appending(path: "photo-\(UUID().uuidString).jpg"))
        } catch {
            note = String(localized: "Couldn't keep the photo: \(error.localizedDescription)")
            return
        }
        kept += 1
        note = nil
        // Unlock, and Pico opens with it attached, ready to say what it's about.
        Task {
            do {
                try await session.openApplication(for: NSUserActivity(activityType: NSUserActivityTypeLockedCameraCapture))
            } catch {
                note = kept == 1
                    ? String(localized: "Photo kept. Unlock and open Pico to send it.")
                    : String(localized: "\(kept) photos kept. Unlock and open Pico to send them.")
            }
        }
    }
}
