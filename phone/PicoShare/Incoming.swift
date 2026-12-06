// What the app you share from hands over, read into a share: Safari's page (its title, address
// and what you selected, from Page.js), a link, text, and images.

import Foundation
import ImageIO
import UIKit
import UniformTypeIdentifiers

struct Incoming: Sendable {
    var title: String?
    var url: URL?
    var text: String?
    var images: [(data: Data, ext: String)] = []

    /// The most images taken from one share.
    static let imageMax = 4

    /// Read what the share sheet was given.
    @MainActor
    static func read(_ items: [NSExtensionItem]) async -> Incoming {
        var found = Incoming()
        // The item's own words: a page's title from most browsers, or the text shared.
        let said = items.lazy.compactMap { ($0.attributedContentText?.string ?? $0.attributedTitle?.string) }.first
        let providers = items.flatMap { $0.attachments ?? [] }
        for provider in providers {
            if provider.hasItemConformingToTypeIdentifier(UTType.propertyList.identifier),
               let page = await page(provider) {
                found.title = found.title ?? page.title
                found.url = found.url ?? page.url
                found.text = found.text ?? page.selection
            } else if provider.hasItemConformingToTypeIdentifier(UTType.url.identifier),
                      let url = await url(provider), found.url == nil {
                found.url = url
            } else if provider.hasItemConformingToTypeIdentifier(UTType.image.identifier),
                      found.images.count < imageMax, let image = await image(provider) {
                found.images.append(image)
            } else if provider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier),
                      let text = await text(provider) {
                if let url = Share.link(in: text), found.url == nil {
                    found.url = url
                } else if found.text == nil {
                    found.text = text
                }
            }
        }
        if let said = said?.trimmingCharacters(in: .whitespacesAndNewlines), !said.isEmpty,
           said != found.url?.absoluteString, said != found.text {
            if found.url != nil {
                found.title = found.title ?? said
            } else {
                found.text = found.text ?? said
            }
        }
        if found.title?.isEmpty == true { found.title = nil }
        if found.text?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == true { found.text = nil }
        // Some apps share the link as its text too.
        if found.text == found.url?.absoluteString { found.text = nil }
        return found
    }

    // MARK: Each kind

    private struct Page: Sendable {
        var title: String?
        var url: URL?
        var selection: String?
    }

    /// Safari's page, read by Page.js.
    private static func page(_ provider: NSItemProvider) async -> Page? {
        await withCheckedContinuation { done in
            provider.loadItem(forTypeIdentifier: UTType.propertyList.identifier) { item, _ in
                let results = (item as? NSDictionary)?[NSExtensionJavaScriptPreprocessingResultsKey] as? [String: Any]
                guard let results else { return done.resume(returning: nil) }
                let title = (results["title"] as? String).flatMap { $0.isEmpty ? nil : $0 }
                let url = (results["url"] as? String).flatMap(URL.init(string:))
                let selection = (results["selection"] as? String).flatMap { $0.isEmpty ? nil : $0 }
                done.resume(returning: Page(title: title, url: url, selection: selection))
            }
        }
    }

    private static func url(_ provider: NSItemProvider) async -> URL? {
        await withCheckedContinuation { done in
            provider.loadItem(forTypeIdentifier: UTType.url.identifier) { item, _ in
                let url = (item as? URL) ?? (item as? NSURL).map { $0 as URL } ?? (item as? String).flatMap(URL.init(string:))
                // A file shared as a link isn't a page pico can open from the Mac.
                done.resume(returning: url?.isFileURL == true ? nil : url)
            }
        }
    }

    private static func text(_ provider: NSItemProvider) async -> String? {
        await withCheckedContinuation { done in
            provider.loadItem(forTypeIdentifier: UTType.plainText.identifier) { item, _ in
                let text = (item as? String) ?? (item as? NSAttributedString)?.string ?? (item as? Data).flatMap { String(data: $0, encoding: .utf8) }
                done.resume(returning: text)
            }
        }
    }

    /// An image, as the Mac's lead can read it: PNG, JPEG, GIF and WebP as they are, up to 10 MB;
    /// anything else (HEIC from the camera) or bigger, as a JPEG at most 2560 pixels across.
    private static func image(_ provider: NSItemProvider) async -> (data: Data, ext: String)? {
        let kept: [(UTType, String)] = [(.png, "png"), (.jpeg, "jpg"), (.gif, "gif"), (.webP, "webp")]
        let types = provider.registeredTypeIdentifiers.compactMap(UTType.init)
        if let (type, ext) = kept.first(where: { pair in types.contains { $0.conforms(to: pair.0) } }),
           let data = await data(provider, type), data.count <= 10 * 1024 * 1024 {
            return (data, ext)
        }
        let original = await data(provider, .image)
        let jpeg: Data? = if let original { Self.jpeg(original) } else { await loadedImage(provider) }
        return jpeg.map { ($0, "jpg") }
    }

    private static func data(_ provider: NSItemProvider, _ type: UTType) async -> Data? {
        await withCheckedContinuation { done in
            _ = provider.loadDataRepresentation(for: type) { data, _ in done.resume(returning: data) }
        }
    }

    /// A screenshot shared from its editor comes as a picture, not a file.
    private static func loadedImage(_ provider: NSItemProvider) async -> Data? {
        await withCheckedContinuation { done in
            provider.loadItem(forTypeIdentifier: UTType.image.identifier) { item, _ in
                if let image = item as? UIImage {
                    done.resume(returning: image.pngData().flatMap(Self.jpeg))
                } else if let url = item as? URL, let data = try? Data(contentsOf: url) {
                    done.resume(returning: Self.jpeg(data))
                } else {
                    done.resume(returning: nil)
                }
            }
        }
    }

    /// Re-encoded as JPEG, at most 2560 pixels on its longer side, turned the right way up.
    static func jpeg(_ data: Data) -> Data? {
        scaled(data, to: 2560).flatMap { UIImage(cgImage: $0).jpegData(compressionQuality: 0.85) }
    }

    /// A small copy to show (decoding the whole photo on every redraw is slow, and a share
    /// extension has little memory).
    static func thumbnail(_ data: Data) -> UIImage? {
        scaled(data, to: 216).map { UIImage(cgImage: $0) }
    }

    private static func scaled(_ data: Data, to pixels: Int) -> CGImage? {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil) else { return nil }
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: pixels,
        ]
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
    }
}
