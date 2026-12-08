// Pico's camera on the lock screen: from the Camera Control, the Action button, or the Pico
// Camera control in Control Center or on the Lock Screen, even while the iPhone is locked
// (Apple's locked camera capture). It can't reach the Mac from here (no network), so what you take
// is kept in this session's folder with the mode it was taken in, and Pico opens (Face ID first)
// and sends it: attached to the prompt, ready for a note, or with the mode's prompt
// (`Pico/Model/Captures.swift`). Without Face ID it waits for the next open.

import AppIntents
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
    /// Your accent and the modes, as the app last said (`PicoCaptureContext`).
    @State private var colour = CameraLook.teal
    @State private var modes = CameraMode.defaults
    /// The app's word on them is in (the camera starts with the modes it'll keep).
    @State private var told = false

    var body: some View {
        Group {
            if told {
                CaptureView(modes: modes, colour: colour, inApp: false, status: status) { taken, mode in keep(taken, mode) }
            } else {
                Color.black
            }
        }
        .ignoresSafeArea()
        .task {
            if let context = try? await PicoCaptureIntent.appContext {
                if let accent = context.colour { colour = accent }
                if let modes = context.modes, !modes.isEmpty { self.modes = modes }
            }
            told = true
        }
    }

    /// Kept in the session's folder with the mode it was taken in; then Pico opens (Face ID
    /// first, when locked) to send it.
    private func keep(_ taken: Captured, _ mode: CameraMode) {
        do {
            try taken.keep(in: session.sessionContentURL, mode: mode.id)
        } catch {
            status = String(localized: "Couldn't keep it: \(error.localizedDescription)")
            return
        }
        status = String(localized: "Opening Pico…")
        let session = session
        Task {
            do {
                try await session.openApplication(for: NSUserActivity(activityType: NSUserActivityTypeLockedCameraCapture))
            } catch {
                status = String(localized: "Kept. It's in Pico when you next open it.")
            }
        }
    }
}
