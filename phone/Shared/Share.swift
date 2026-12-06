// Something shared to pico from another app (the share sheet): a page, a link, text or images,
// and what you said to do with it. Kept on the phone until the Mac has it.

import Foundation

struct Share: Codable, Identifiable, Equatable, Sendable {
    /// Also the `Idempotency-Key` it's sent with: however often it's sent, the Mac takes it once.
    var id = UUID()
    var createdAt = Date()
    /// What to do with it, in your words ("summarize this"). May be empty.
    var comment = ""
    /// The page's title.
    var title: String?
    var url: URL?
    /// The text you selected, or shared.
    var text: String?
    /// Its images: files next to it in the queue's folder.
    var images: [String] = []
    /// The Mac has it: the signal it became (sent from the share sheet). The app shows its reply.
    var signalId: Int?
    /// The Mac said no (not a lost connection): why. It waits for Try Again in the app.
    var failure: String?

    /// The most text sent: a whole page selected is cut.
    static let textMax = 10_000

    /// Nothing to send.
    var isEmpty: Bool {
        url == nil && (text ?? "").isEmpty && images.isEmpty
    }

    /// What the lead reads: your comment, then what was shared, the page's words marked as the
    /// page's. Images go as attachments.
    var message: String {
        var lines: [String] = []
        let said = comment.trimmingCharacters(in: .whitespacesAndNewlines)
        if !said.isEmpty {
            lines.append(said)
            lines.append("")
        }
        lines.append("Shared from my iPhone:")
        if let title = title?.trimmingCharacters(in: .whitespacesAndNewlines), !title.isEmpty {
            lines.append("Title: \(title)")
        }
        if let url { lines.append("Link: \(url.absoluteString)") }
        if let text = text?.trimmingCharacters(in: .whitespacesAndNewlines), !text.isEmpty {
            lines.append(url == nil && title == nil ? "Text (not my words):" : "Selected text (the page's words, not mine):")
            var kept = String(text.prefix(Share.textMax))
            if text.count > Share.textMax {
                kept += "\n… (cut: \(text.count - Share.textMax) more characters)"
            }
            lines += kept.split(separator: "\n", omittingEmptySubsequences: false).map { "> \($0)" }
        }
        if !images.isEmpty, url == nil, text == nil {
            lines.append(images.count == 1 ? "An image." : "\(images.count) images.")
        }
        return lines.joined(separator: "\n")
    }

    /// One line to show it by: what you said, and what it is.
    var headline: String {
        let said = comment.trimmingCharacters(in: .whitespacesAndNewlines)
        let what = title.flatMap { $0.isEmpty ? nil : $0 }
            ?? url?.host(percentEncoded: false)
            ?? text.map { String($0.prefix(80)) }
            ?? (images.count == 1 ? String(localized: "an image") : String(localized: "\(images.count) images"))
        return said.isEmpty ? String(localized: "Shared: \(what)") : "\(said) · \(what)"
    }
}

extension Share {
    /// A shared text that's only a web address is a link.
    static func link(in text: String) -> URL? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.contains(where: \.isWhitespace),
              let url = URL(string: trimmed),
              let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https",
              url.host() != nil
        else { return nil }
        return url
    }
}
