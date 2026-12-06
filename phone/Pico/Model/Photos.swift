// Photos you show pico: taken in the app, chosen from your library, or taken on the locked
// iPhone (the capture extension keeps those where the app picks them up once you unlock).

import Foundation
import LockedCameraCapture
import UIKit

/// A photo going with a message, ready to send.
struct Photo: Identifiable, Equatable, Sendable {
    let id = UUID()
    /// What's sent: upright, at most `UIImage.photoSide` on its longest side.
    let jpeg: Data
    /// What it shows.
    let preview: UIImage

    private init(jpeg: Data, preview: UIImage) {
        self.jpeg = jpeg
        self.preview = preview
    }

    init?(image: UIImage) {
        guard let jpeg = image.photoJPEG(), let preview = UIImage(data: jpeg) else { return nil }
        self.init(jpeg: jpeg, preview: preview)
    }

    /// A file the capture extension kept (already made for pico: kept as it is), or any image.
    init?(file: URL) {
        guard let data = try? Data(contentsOf: file), let image = UIImage(data: data) else { return nil }
        if file.pathExtension.lowercased() == "jpg", max(image.size.width, image.size.height) <= UIImage.photoSide {
            self.init(jpeg: data, preview: image)
        } else {
            self.init(image: image)
        }
    }

    static func == (a: Photo, b: Photo) -> Bool { a.id == b.id }
}

/// What the capture extension took while the iPhone was locked.
enum LockedPhotos {
    /// Follows what the capture extension keeps, for as long as the app runs: the photos of
    /// each of its sessions go to `found` (oldest first), then the session's folder is let go.
    @MainActor
    static func follow(_ found: @escaping @MainActor ([Photo]) -> Void) async {
        let manager = LockedCameraCaptureManager.shared
        for await update in manager.sessionContentUpdates {
            let folders: [URL] = switch update {
            case .initial(let urls): urls
            case .added(let url): [url]
            case .removed: []
            @unknown default: []
            }
            for folder in folders {
                let photos = read(folder)
                if !photos.isEmpty { found(photos) }
                try? await manager.invalidateSessionContent(at: folder)
            }
        }
    }

    /// The photos in one of the extension's folders, oldest first.
    static func read(_ folder: URL) -> [Photo] {
        let files = (try? FileManager.default.contentsOfDirectory(
            at: folder,
            includingPropertiesForKeys: [.creationDateKey],
            options: [.skipsHiddenFiles]
        )) ?? []
        func made(_ url: URL) -> Date {
            (try? url.resourceValues(forKeys: [.creationDateKey]).creationDate) ?? .distantPast
        }
        return files
            .filter { ["jpg", "jpeg", "heic", "png"].contains($0.pathExtension.lowercased()) }
            .sorted { made($0) < made($1) }
            .compactMap(Photo.init(file:))
    }
}
