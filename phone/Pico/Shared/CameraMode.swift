// The modes of Pico's camera: what happens with what you take. Ask (it's attached to the prompt,
// for you to add a note), Describe, Find similar, and your own, each with an icon and a prompt
// that goes with the photo at once. They're kept on the Mac (`crates/core/src/camera.rs`,
// `GET/PUT /v1/camera/modes`), so Pico can add one when you ask; the app keeps the last it heard
// and tells the lock screen's camera (`PicoCaptureContext`). Shared by the app, its controls and
// its camera.

import Foundation

struct CameraMode: Codable, Hashable, Identifiable, Sendable {
    /// `ask`, `describe`, `similar` for Pico's own; `m1`, `m2`… for yours; empty for a new one.
    var id: String
    /// As the camera shows it: "Describe".
    var name: String
    /// An SF Symbol's name: `text.viewfinder`.
    var symbol: String
    /// Sent with the photo or video at once. Empty: it's attached to the prompt for you.
    var prompt: String = ""

    init(id: String, name: String, symbol: String, prompt: String = "") {
        self.id = id
        self.name = name
        self.symbol = symbol
        self.prompt = prompt
    }

    init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decodeIfPresent(String.self, forKey: .id) ?? ""
        name = try c.decode(String.self, forKey: .name)
        symbol = try c.decode(String.self, forKey: .symbol)
        prompt = try c.decodeIfPresent(String.self, forKey: .prompt) ?? ""
    }

    /// It sends its prompt with what you take, at once; otherwise what you take waits in the
    /// prompt for a note.
    var sends: Bool { !prompt.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    /// What the camera says under the modes: what happens when you take one.
    var hint: String {
        sends ? prompt : String(localized: "Goes to the prompt, for you to add a note")
    }

    /// Ask: always there, always first.
    static let ask = CameraMode(id: "ask", name: "Ask", symbol: "text.bubble")

    /// Pico's own, until the Mac says otherwise (the same as `camera::defaults` there).
    static let defaults: [CameraMode] = [
        .ask,
        CameraMode(id: "describe", name: "Describe", symbol: "text.viewfinder", prompt: "Describe what's in this."),
        CameraMode(
            id: "similar",
            name: "Find similar",
            symbol: "magnifyingglass",
            prompt: "Find things like what's in this online: what it is, where to buy it, and roughly what it costs."
        ),
    ]

    /// The most the Mac keeps.
    static let max = 10
    /// The longest name the Mac keeps.
    static let longestName = 20
    /// The longest prompt the Mac keeps.
    static let longestPrompt = 300

    /// As the lock screen's camera gets it: what it shows, not all of the prompt (Apple keeps
    /// what the app tells it under 4 KB). The app sends the whole prompt, by the mode's id.
    var forLockScreen: CameraMode {
        var short = self
        if short.prompt.count > 80 { short.prompt = String(short.prompt.prefix(79)) + "…" }
        return short
    }
}

/// The modes as the app last heard them from the Mac, kept for when it can't reach it (and for the
/// lock screen's camera).
enum CameraModes {
    private static let key = "camera.modes"

    static func saved(in defaults: UserDefaults = .standard) -> [CameraMode] {
        guard let data = defaults.data(forKey: key),
              let modes = try? JSONDecoder().decode([CameraMode].self, from: data),
              !modes.isEmpty
        else { return CameraMode.defaults }
        return modes
    }

    static func keep(_ modes: [CameraMode], in defaults: UserDefaults = .standard) {
        if let data = try? JSONEncoder().encode(modes) { defaults.set(data, forKey: key) }
    }
}
