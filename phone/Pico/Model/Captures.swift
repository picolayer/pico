// What Pico's camera took on the lock screen (`PicoCamera`), waiting in its session folders (the
// system moves each into the app's container when the camera closes) until it reaches the Mac:
// `AppModel.sendCaptures` sends each session as one message to Pico, then lets the folder go.

import Foundation
import LockedCameraCapture

@MainActor
enum Captures {
    /// Session folders not sent yet.
    private(set) static var waiting: [URL] = []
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
