// Pico in Siri, Spotlight, Shortcuts and the Action button's Shortcut list, with nothing to set
// up: "Ask Pico", "Show Pico a photo".

import AppIntents

struct PicoShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: AskIntent(),
            phrases: [
                "Ask \(.applicationName)",
                "Talk to \(.applicationName)",
                "Tell \(.applicationName) something",
            ],
            shortTitle: "Ask Pico",
            systemImageName: "text.bubble"
        )
        AppShortcut(
            intent: PhotoIntent(),
            phrases: [
                "Show \(.applicationName) a photo",
                "Take a photo for \(.applicationName)",
            ],
            shortTitle: "Show a Photo",
            systemImageName: "camera"
        )
    }
}

/// "Show Pico a photo": open on the camera (for Siri, Shortcuts and the Action button's
/// Shortcut; the camera control uses `CaptureIntent`).
struct PhotoIntent: AppIntent {
    static let title: LocalizedStringResource = "Show Pico a Photo"
    static let description = IntentDescription("Opens Pico's camera: take a photo, say what it's about, and send it.")
    static let supportedModes: IntentModes = .foreground

    @MainActor
    func perform() async throws -> some IntentResult {
        Launches.ask(.camera)
        return .result()
    }
}
