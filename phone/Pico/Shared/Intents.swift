// What Pico offers the rest of the iPhone, shared by the app, its controls (`PicoActivity`) and
// its camera (`PicoCamera`): Pico's camera, opening Pico, and opening it ready to ask. The
// controls put them in Control Center, on the Lock Screen and on the Action button; the Camera
// Control opens Pico's camera too. The app's own shortcuts (Siri, the Shortcuts app) are in
// `App/Shortcuts.swift`. What the app does when one of these opens it: `Captures.swift`, and
// `IntentInbox` here.

import AppIntents
import Foundation

/// Pico's camera: a photo or video that goes to Pico as soon as it's taken. From the Camera
/// Control, the Action button or a control, even while the iPhone is locked (`PicoCamera`); in
/// the app when it's unlocked.
struct PicoCaptureIntent: CameraCaptureIntent {
    typealias AppContext = PicoCaptureContext

    static let title: LocalizedStringResource = "Pico Camera"
    static let description = IntentDescription("Take a photo or video and send it to Pico.")

    @MainActor
    func perform() async throws -> some IntentResult {
        IntentInbox.ask(.camera)
        return .result()
    }
}

/// What the app tells the lock screen's camera (it can't read the app's settings): your accent.
struct PicoCaptureContext: Codable, Sendable {
    /// The accent's shade Pico is drawn in.
    var colour: UInt32?
}

/// Opens Pico.
struct OpenPicoIntent: AppIntent {
    static let title: LocalizedStringResource = "Open Pico"
    static let description = IntentDescription("Open Pico: what needs you, the work, and a line to Pico.")
    static let openAppWhenRun = true

    @MainActor
    func perform() async throws -> some IntentResult {
        .result()
    }
}

/// Opens Pico ready to type (or dictate) what to ask or tell it.
struct AskPicoIntent: AppIntent {
    static let title: LocalizedStringResource = "Ask Pico"
    static let description = IntentDescription("Open Pico ready to ask or tell it something.")
    static let openAppWhenRun = true

    @MainActor
    func perform() async throws -> some IntentResult {
        IntentInbox.ask(.prompt)
        return .result()
    }
}

/// What a shortcut or control asked the app to show, kept until the app is ready to (it may be
/// just launching).
@MainActor
enum IntentInbox {
    enum Ask: Equatable, Sendable {
        /// The prompt, ready to type.
        case prompt
        /// Pico's camera.
        case camera
    }

    /// Asked and not yet shown.
    private(set) static var pending: Ask?

    static func ask(_ ask: Ask) {
        pending = ask
        NotificationCenter.default.post(name: .picoAsked, object: nil)
    }

    /// What's asked, taken (shown once).
    static func take() -> Ask? {
        defer { pending = nil }
        return pending
    }
}

extension Notification.Name {
    /// A shortcut or control asked for something (`IntentInbox`).
    static let picoAsked = Notification.Name("pico.asked")
}

/// What the camera took, kept as a file until it's sent: in the camera's session folder while
/// the iPhone is locked (it can't reach the Mac), or a temporary one in the app.
enum Captured: Equatable, Sendable {
    /// A JPEG.
    case photo(Data)
    /// A movie the camera recorded, where it left it.
    case video(URL)

    /// Keeps it in `folder` under a name that says what it is and when: `photo-…jpg`,
    /// `video-…mov`.
    @discardableResult
    func keep(in folder: URL, at date: Date = .now) throws -> URL {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let stamp = Self.stamp(date)
        switch self {
        case .photo(let jpeg):
            let file = folder.appending(path: "photo-\(stamp).jpg")
            try jpeg.write(to: file)
            return file
        case .video(let movie):
            let file = folder.appending(path: "video-\(stamp).\(movie.pathExtension.isEmpty ? "mov" : movie.pathExtension.lowercased())")
            try FileManager.default.copyItem(at: movie, to: file)
            return file
        }
    }

    /// `2026-12-07-203105`: names that sort by time.
    static func stamp(_ date: Date) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "yyyy-MM-dd-HHmmss"
        return f.string(from: date)
    }

    /// The files in `folder` that are photos or videos, oldest first.
    static func files(in folder: URL) -> [URL] {
        let all = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        return all.filter { type(of: $0) != nil }.sorted { $0.lastPathComponent < $1.lastPathComponent }
    }

    /// The file's media type, for the ones the camera makes.
    static func type(of file: URL) -> String? {
        switch file.pathExtension.lowercased() {
        case "jpg", "jpeg": "image/jpeg"
        case "heic": "image/heic"
        case "png": "image/png"
        case "mov": "video/quicktime"
        case "mp4", "m4v": "video/mp4"
        default: nil
        }
    }
}
