// Notifications from the Mac: asking for them once linked, telling the Mac where to send them
// (the address Apple's push service gives this iPhone), what the lock screen offers on them, and
// doing that without opening the app.

import Foundation
import UserNotifications

/// What a notification is about, from its payload (`about`: `d12`, `c156`).
enum NoteItem: Equatable, Sendable {
    case decision(Int)
    case card(Int)

    init?(_ about: String?) {
        guard let about, let kind = about.first, let id = Int(about.dropFirst()) else { return nil }
        switch kind {
        case "d": self = .decision(id)
        case "c": self = .card(id)
        default: return nil
        }
    }

    /// Where tapping it goes.
    var route: Route {
        switch self {
        case .decision(let id): .decision(id)
        case .card(let id): .card(id)
        }
    }

    /// How the Mac names it, and the notification's id (Apple's collapse id).
    var key: String {
        switch self {
        case .decision(let id): "d\(id)"
        case .card(let id): "c\(id)"
        }
    }
}

/// The buttons a notification has on the lock screen. Each one asks for Face ID first: nobody
/// acts for you on a phone you left on the table.
enum NoteAction: String, CaseIterable, Sendable {
    /// Something urgent: you're on it. It stops ringing, and isn't brought up again.
    case ack
    /// A card: done with it.
    case done
    case inAnHour = "later-hour"
    case tomorrow = "later-tomorrow"
    /// A decision: ask about it (typed).
    case ask
    /// A card: tell pico something about it (typed).
    case tell
}

enum Notes {
    /// Notification categories, as the Mac names them in `aps.category`.
    static let decisionCategory = "decision"
    static let cardCategory = "card"
    /// The same, when they ring: "I'm on it" first.
    static let urgentDecisionCategory = "urgent-decision"
    static let urgentCardCategory = "urgent-card"

    static var categories: Set<UNNotificationCategory> {
        let unlocked: UNNotificationActionOptions = [.authenticationRequired]
        let hour = UNNotificationAction(
            identifier: NoteAction.inAnHour.rawValue, title: String(localized: "In 1 hour"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "clock"))
        let tomorrow = UNNotificationAction(
            identifier: NoteAction.tomorrow.rawValue, title: String(localized: "Tomorrow at 9:00"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "sunrise"))
        let done = UNNotificationAction(
            identifier: NoteAction.done.rawValue, title: String(localized: "Done"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "checkmark"))
        let ask = UNTextInputNotificationAction(
            identifier: NoteAction.ask.rawValue, title: String(localized: "Ask about it"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "questionmark.bubble"),
            textInputButtonTitle: String(localized: "Ask"),
            textInputPlaceholder: String(localized: "What do you want to know?"))
        let tell = UNTextInputNotificationAction(
            identifier: NoteAction.tell.rawValue, title: String(localized: "Tell pico"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "text.bubble"),
            textInputButtonTitle: String(localized: "Send"),
            textInputPlaceholder: String(localized: "About this…"))
        let onIt = UNNotificationAction(
            identifier: NoteAction.ack.rawValue, title: String(localized: "I'm on it"), options: unlocked,
            icon: UNNotificationActionIcon(systemImageName: "hand.raised"))
        return [
            UNNotificationCategory(identifier: decisionCategory, actions: [ask, hour, tomorrow], intentIdentifiers: []),
            UNNotificationCategory(identifier: cardCategory, actions: [done, tell, hour, tomorrow], intentIdentifiers: []),
            UNNotificationCategory(identifier: urgentDecisionCategory, actions: [onIt, ask, hour], intentIdentifiers: []),
            UNNotificationCategory(identifier: urgentCardCategory, actions: [onIt, done, tell, hour], intentIdentifiers: []),
        ]
    }

    /// Which of Apple's push services this build gets notifications from: apps built from Xcode
    /// carry a profile that says `development` (the sandbox); TestFlight and App Store builds
    /// carry none and use production.
    static let service: String = {
        guard let url = Bundle.main.url(forResource: "embedded", withExtension: "mobileprovision"),
              let data = try? Data(contentsOf: url)
        else { return "production" }
        return service(inProfile: data)
    }()

    /// The push service a provisioning profile's entitlements name (`aps-environment`).
    static func service(inProfile data: Data) -> String {
        // A signed envelope around a property list: the list itself is plain text inside it.
        guard let text = String(data: data, encoding: .isoLatin1),
              let start = text.range(of: "<?xml"),
              let end = text.range(of: "</plist>"),
              let list = try? PropertyListSerialization.propertyList(
                  from: Data(text[start.lowerBound..<end.upperBound].utf8), format: nil) as? [String: Any],
              let entitlements = list["Entitlements"] as? [String: Any],
              let aps = entitlements["aps-environment"] as? String
        else { return "sandbox" }
        return aps == "production" ? "production" : "sandbox"
    }

    /// Takes away notifications about what's settled (answered, done, put off), leaving those
    /// about what still waits (`open`, by key).
    static func clear(keeping open: Set<String>) async {
        let center = UNUserNotificationCenter.current()
        let delivered = await center.deliveredNotifications()
        let settled = delivered.compactMap { note -> String? in
            guard let item = NoteItem(note.request.content.userInfo["about"] as? String) else { return nil }
            return open.contains(item.key) ? nil : note.request.identifier
        }
        if !settled.isEmpty {
            center.removeDeliveredNotifications(withIdentifiers: settled)
        }
    }

    /// Says on the lock screen that a button didn't work (the app isn't open to say it).
    static func failed(_ what: String) async {
        let content = UNMutableNotificationContent()
        content.title = String(localized: "Not done")
        content.body = what
        let request = UNNotificationRequest(identifier: "failed-\(UUID().uuidString)", content: content, trigger: nil)
        try? await UNUserNotificationCenter.current().add(request)
    }
}
