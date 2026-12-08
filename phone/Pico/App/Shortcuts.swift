// Pico's own shortcuts, there as soon as the app is installed: in the Shortcuts app, for Siri, in
// Spotlight, and for the Action button (Settings → Action Button → Shortcut). Open Pico, ask it
// something, tell it something without opening it, hear what needs you, and Pico's camera. The
// ones the controls share are in `Shared/Intents.swift`; how to set up the buttons is in
// Settings → Buttons (`ButtonsView`).

import AppIntents

/// Sends Pico a message without opening the app (Siri asks what).
struct TellPicoIntent: AppIntent {
    static let title: LocalizedStringResource = "Tell Pico"
    static let description = IntentDescription("Send Pico a message, without opening the app.")

    @Parameter(title: "Message", requestValueDialog: "What do you want to tell Pico?")
    var text: String

    @Dependency private var model: AppModel

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        if let problem = await model.tell(text) {
            return .result(dialog: "\(problem)")
        }
        return .result(dialog: "Sent to Pico.")
    }
}

/// What needs you, said back (from the brief on the Mac, as it is now).
struct WhatNeedsMeIntent: AppIntent {
    static let title: LocalizedStringResource = "What Needs Me"
    static let description = IntentDescription("Hear what needs you in Pico, and what's running.")

    @Dependency private var model: AppModel

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog & ReturnsValue<String> {
        let summary = await model.whatNeedsYou()
        return .result(value: summary, dialog: "\(summary)")
    }
}

struct PicoShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: OpenPicoIntent(),
            phrases: ["Open \(.applicationName)"],
            shortTitle: "Open Pico",
            systemImageName: "circle.circle")
        AppShortcut(
            intent: AskPicoIntent(),
            phrases: ["Ask \(.applicationName)", "Ask \(.applicationName) something"],
            shortTitle: "Ask Pico",
            systemImageName: "text.bubble")
        AppShortcut(
            intent: TellPicoIntent(),
            phrases: ["Tell \(.applicationName)", "Send a message to \(.applicationName)"],
            shortTitle: "Tell Pico",
            systemImageName: "paperplane")
        AppShortcut(
            intent: WhatNeedsMeIntent(),
            phrases: ["What needs me in \(.applicationName)", "What does \(.applicationName) need from me"],
            shortTitle: "What Needs Me",
            systemImageName: "exclamationmark.bubble")
        AppShortcut(
            intent: PicoCaptureIntent(),
            phrases: ["\(.applicationName) camera", "Take a photo for \(.applicationName)"],
            shortTitle: "Pico Camera",
            systemImageName: "camera")
    }
}
