// Ringing: an urgent notification (production or customers hurting) also rings like an alarm,
// through silent mode and Focus, until it's stopped (AlarmKit). The notification extension starts
// it as the notification arrives, even with pico closed; the app does too when it's woken or open.
// One alarm per card or decision, so a reminder rings that one again and the extension and the app
// never both ring. Built into the app and the extension (PicoAlerts).

import AlarmKit
import AppIntents
import CryptoKit
import Foundation
import SwiftUI

/// What an alarm is about: the card or decision (`c156`, `d12`).
struct RingAbout: AlarmMetadata {
    var about: String?
}

enum Ring {
    /// Whether a notification asks to ring (`"ring": true`, from the Mac).
    static func wanted(_ userInfo: [AnyHashable: Any]) -> Bool {
        userInfo["ring"] as? Bool == true
    }

    /// The alarm for a card or decision: always the same one (a name-based UUID).
    static func id(for about: String) -> UUID {
        var b = Array(SHA256.hash(data: Data("pico.ring.\(about)".utf8)).prefix(16))
        b[6] = (b[6] & 0x0F) | 0x50 // version 5: from a name
        b[8] = (b[8] & 0x3F) | 0x80 // RFC 4122
        return UUID(uuid: (b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]))
    }

    /// Whether alarms are allowed (asked once, by the app).
    static var allowed: Bool {
        AlarmManager.shared.authorizationState == .authorized
    }

    /// Ring about `title` in `seconds`. False when it can't (alarms aren't allowed, or AlarmKit
    /// said no): the notification still shows, time-sensitive. Already ringing about it: nothing
    /// more.
    @discardableResult
    static func start(title: String, about: String?, in seconds: TimeInterval = 1) async -> Bool {
        let manager = AlarmManager.shared
        // Turned down: a notification only. Otherwise try: the extension may not see the app's yes
        // as its own, and AlarmKit says no if it really isn't allowed.
        guard manager.authorizationState != .denied else { return false }
        let id = about.map(id(for:)) ?? UUID()
        if let alarms = try? manager.alarms, alarms.contains(where: { $0.id == id }) { return true }
        // "I'm on it": stops it, and tells the Mac (no more reminders, so no more ringing).
        let onIt = about.map { _ in
            AlarmButton(text: "I'm on it", textColor: .white, systemImageName: "hand.raised.fill")
        }
        let text = LocalizedStringResource(String.LocalizationValue(title))
        let alert: AlarmPresentation.Alert
        if #available(iOS 26.1, *) {
            alert = AlarmPresentation.Alert(
                title: text, secondaryButton: onIt, secondaryButtonBehavior: onIt == nil ? nil : .custom)
        } else {
            alert = AlarmPresentation.Alert(
                title: text,
                stopButton: AlarmButton(text: "Stop", textColor: .white, systemImageName: "stop.fill"),
                secondaryButton: onIt, secondaryButtonBehavior: onIt == nil ? nil : .custom)
        }
        let attributes = AlarmAttributes<RingAbout>(
            presentation: AlarmPresentation(alert: alert), metadata: RingAbout(about: about), tintColor: .red)
        let configuration = AlarmManager.AlarmConfiguration<RingAbout>.alarm(
            schedule: .fixed(Date.now.addingTimeInterval(seconds)),
            attributes: attributes,
            secondaryIntent: about.map { AcknowledgeIntent(about: $0) })
        do {
            _ = try await manager.schedule(id: id, configuration: configuration)
            return true
        } catch {
            return false
        }
    }

    /// Stop ringing about `about`: it's done, put off, or you're on it.
    static func stop(about: String) {
        let id = id(for: about)
        let manager = AlarmManager.shared
        guard let alarms = try? manager.alarms, let alarm = alarms.first(where: { $0.id == id }) else { return }
        if alarm.state == .alerting {
            try? manager.stop(id: id)
        } else {
            try? manager.cancel(id: id)
        }
    }
}

/// "I'm on it", on a ringing alarm: the alarm stops, and the Mac stops bringing it up. Run in the
/// app (launched in the background if it isn't running); in the extension it's only described.
struct AcknowledgeIntent: LiveActivityIntent {
    static let title: LocalizedStringResource = "I'm on it"
    static let isDiscoverable = false

    @Parameter(title: "About")
    var about: String

    init() {}

    init(about: String) {
        self.about = about
    }

    func perform() async throws -> some IntentResult {
        #if !PICO_EXTENSION
        await AppModel.onIt(about)
        #endif
        return .result()
    }
}
