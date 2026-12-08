// Pico's camera on the lock screen: from the Camera Control, the Action button, or the Pico
// Camera control in Control Center or on the Lock Screen, even while the iPhone is locked
// (Apple's locked camera capture). It can't reach the Mac from here (no network), so what you take
// is kept in this session's folder, and Pico opens (Face ID first) and sends it to Pico on the Mac
// (`Pico/Model/Captures.swift`). Without Face ID it waits, and goes when Pico next opens.

import ExtensionKit
import LockedCameraCapture
import SwiftUI

@main
struct PicoCamera: @MainActor LockedCameraCaptureExtension {
    var body: some LockedCameraCaptureExtensionScene {
        LockedCameraCaptureUIScene { session in
            CaptureScreen(session: session)
        }
    }
}

struct CaptureScreen: View {
    let session: LockedCameraCaptureSession
    /// What happened to the last one, over the camera.
    @State private var status: String?
    /// A new camera after each one (the picker stays on what it took otherwise).
    @State private var shots = 0

    var body: some View {
        ZStack(alignment: .top) {
            CaptureCamera { taken in keep(taken) }
                .id(shots)
                .ignoresSafeArea()
            if let status {
                Text(status)
                    .font(.callout.weight(.medium))
                    .foregroundStyle(.white)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 8)
                    .background(.black.opacity(0.7), in: Capsule())
                    .padding(.top, 56)
            }
        }
    }

    private func keep(_ taken: Captured?) {
        guard let taken else { return }
        do {
            try taken.keep(in: session.sessionContentURL)
        } catch {
            status = String(localized: "Couldn't keep it: \(error.localizedDescription)")
            return
        }
        shots += 1
        status = String(localized: "Opening Pico to send it…")
        let session = session
        Task {
            do {
                try await session.openApplication(for: NSUserActivity(activityType: NSUserActivityTypeLockedCameraCapture))
            } catch {
                status = String(localized: "Kept. It goes to Pico when you open it.")
            }
        }
    }
}
