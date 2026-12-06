// What you shared, kept on the phone until the Mac has it: a folder in the App Group, one JSON
// file per share, its images next to it. The share sheet writes a share here before its first
// try to send it, so nothing is lost when the Mac can't be reached or the share sheet is closed;
// the app sends what's left, oldest first, when it can reach the Mac.

import Foundation

struct ShareQueue: Sendable {
    let folder: URL

    /// The queue both the app and the share sheet use. Nil in a build without the App Group.
    static var shared: ShareQueue? {
        AppGroup.folder.map { ShareQueue(folder: $0.appending(path: "Shares", directoryHint: .isDirectory)) }
    }

    /// Readable after the first unlock since a restart, like the link in the Keychain.
    private static let protection: Data.WritingOptions = [.atomic, .completeFileProtectionUntilFirstUserAuthentication]

    private func file(_ id: UUID) -> URL {
        folder.appending(path: "\(id.uuidString).json")
    }

    func image(_ name: String) -> URL {
        folder.appending(path: name)
    }

    /// Keep `share` with its images (data and file extension); returns it naming them.
    @discardableResult
    func add(_ share: Share, images: [(data: Data, ext: String)] = []) throws -> Share {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        var share = share
        share.images = []
        for (n, image) in images.enumerated() {
            let name = "\(share.id.uuidString)-\(n + 1).\(image.ext)"
            try image.data.write(to: self.image(name), options: Self.protection)
            share.images.append(name)
        }
        try save(share)
        return share
    }

    /// Write it again, as it is now (sent, or refused).
    func save(_ share: Share) throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let data = try Self.encoder.encode(share)
        try data.write(to: file(share.id), options: Self.protection)
    }

    /// Every share kept, oldest first.
    func all() -> [Share] {
        let files = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        return files
            .filter { $0.pathExtension == "json" }
            .compactMap { try? Self.decoder.decode(Share.self, from: Data(contentsOf: $0)) }
            .sorted { ($0.createdAt, $0.id.uuidString) < ($1.createdAt, $1.id.uuidString) }
    }

    func share(_ id: UUID) -> Share? {
        try? Self.decoder.decode(Share.self, from: Data(contentsOf: file(id)))
    }

    /// Gone: sent and seen, or discarded. Its images go with it.
    func remove(_ id: UUID) {
        let images = share(id)?.images ?? []
        for name in images { try? FileManager.default.removeItem(at: image(name)) }
        try? FileManager.default.removeItem(at: file(id))
    }

    // Dates as numbers (the default): to the fraction of a second, so the order holds.
    private static let encoder = JSONEncoder()
    private static let decoder = JSONDecoder()
}
