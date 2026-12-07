// The last brief the Mac sent, kept on the phone: the app opens on it, and says it's catching up,
// instead of starting blank (as the Mac's panel keeps its last brief).

import Foundation

enum BriefCache {
    static var url: URL {
        URL.applicationSupportDirectory.appending(path: "brief.json")
    }

    static func load(from url: URL = url) -> Brief? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? Wire.decoder.decode(Brief.self, from: data)
    }

    static func save(_ brief: Brief, to url: URL = url) {
        guard let data = try? Wire.encoder.encode(brief) else { return }
        try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? data.write(to: url, options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
    }

    static func clear(at url: URL = url) {
        try? FileManager.default.removeItem(at: url)
    }
}
