// Opening Pico from outside it: the Action button, Camera Control, Control Center, the Lock
// Screen, Siri and Shortcuts. These are in the app and in both extensions (the system reads each
// one's to know what a control does), but they only run in the app, which then opens on the
// prompt or on the camera. Locked, the camera control opens Pico's capture extension instead.

import AppIntents

/// Where Pico opens when something outside it asks.
enum Launch: String, Sendable, Equatable {
    /// The prompt, ready to type or dictate.
    case prompt
    /// The camera, to show Pico a photo.
    case camera
}

/// Hands a launch to the app once it's listening: an intent can run before the first screen
/// does (Pico wasn't open), so the last one asked waits until then.
@MainActor
enum Launches {
    private static var handler: ((Launch) -> Void)?
    private(set) static var waiting: Launch?

    static func ask(_ launch: Launch) {
        if let handler {
            handler(launch)
        } else {
            waiting = launch
        }
    }

    /// From now on, `handle` gets each launch (first the one waiting, if any).
    static func listen(_ handle: @escaping (Launch) -> Void) {
        handler = handle
        if let launch = waiting {
            waiting = nil
            handle(launch)
        }
    }

    /// For tests: nobody listening, nothing waiting.
    static func reset() {
        handler = nil
        waiting = nil
    }
}

/// "Ask Pico": open on the prompt, ready to type or dictate.
struct AskIntent: AppIntent {
    static let title: LocalizedStringResource = "Ask Pico"
    static let description = IntentDescription("Opens Pico ready to type or dictate.")
    static let supportedModes: IntentModes = .foreground

    @MainActor
    func perform() async throws -> some IntentResult {
        Launches.ask(.prompt)
        return .result()
    }
}

/// The camera control's action (Camera Control, the Action button, Control Center, the Lock
/// Screen). Unlocked, the system opens Pico and runs this there; locked, it opens the capture
/// extension, which keeps the photo for the app to pick up once you unlock.
struct CaptureIntent: CameraCaptureIntent {
    static let title: LocalizedStringResource = "Pico Camera"
    static let description = IntentDescription("Take a photo and show it to Pico.")

    @MainActor
    func perform() async throws -> some IntentResult {
        Launches.ask(.camera)
        return .result()
    }
}
