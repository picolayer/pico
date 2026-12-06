// Urgent alerts: what rings like an alarm on this iPhone (Settings → Urgent alerts), and what the
// Mac is told about it, with the address its notifications go to.

import Foundation

/// What rings on this iPhone. Kept on it, and sent to the Mac, which marks those notifications to
/// ring (and makes them critical where that's allowed).
struct RingPrefs: Codable, Equatable, Sendable {
    /// Urgent ones ring at all.
    var on = true
    /// Up to which priority: `P0` (production or customers hurting) or `P1` (also a person waiting
    /// on you, or your main work blocked).
    var upTo = "P0"

    /// The priorities that ring, as the Mac names them.
    var priorities: [String] {
        guard on else { return [] }
        return upTo == "P1" ? ["P0", "P1"] : ["P0"]
    }

    private static let key = "pico.ring"

    static func load(_ defaults: UserDefaults = .standard) -> RingPrefs {
        guard let data = defaults.data(forKey: key), let prefs = try? JSONDecoder().decode(RingPrefs.self, from: data)
        else { return RingPrefs() }
        return prefs
    }

    func save(_ defaults: UserDefaults = .standard) {
        defaults.set(try? JSONEncoder().encode(self), forKey: Self.key)
    }
}

/// `POST /v1/devices/{id}/push`: where this iPhone's notifications go (nil: nowhere), on which of
/// Apple's services, and how urgent ones should reach it.
struct PushRegistration: Encodable, Equatable, Sendable {
    struct Alerts: Encodable, Equatable, Sendable {
        /// The priorities that ring.
        var ring: [String]
        /// Critical alerts are allowed (sound on silent and in Do Not Disturb).
        var critical: Bool
        /// Alarms are allowed (AlarmKit): what rings rings as an alarm.
        var alarms: Bool
    }

    var token: String?
    var env: String
    var alerts: Alerts
}
