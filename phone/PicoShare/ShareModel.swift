// The share sheet's state: what's being shared, what you say about it, and how sending went.
// A share is kept on the phone before it's sent, so if the Mac can't be reached it waits there
// and the app sends it later.

import Foundation
import LinkPresentation
import Observation
import UIKit

@MainActor
@Observable
final class ShareModel {
    enum Phase: Equatable {
        case reading
        case ready
        case sending
        /// The Mac has it.
        case sent
        /// Kept on this iPhone, for the app to send when it can reach the Mac.
        case saved(String)
        /// The Mac said no; kept, for Try Again in the app.
        case refused(String)
        /// Nothing pico can take (or nothing it can keep).
        case failed(String)
    }

    private(set) var phase = Phase.reading
    private(set) var incoming = Incoming()
    /// The images, small, to show.
    private(set) var thumbnails: [UIImage] = []
    var comment = ""
    /// The Mac to send to; nil until this iPhone is linked (in the app).
    let link: MacLink?
    private let queue = ShareQueue.shared

    /// Ready-made things to say, tapped in.
    static let suggestions = [
        String(localized: "Summarize this"),
        String(localized: "Save as an idea"),
        String(localized: "Look into it"),
    ]

    init(link: MacLink? = LinkStore.load()) {
        self.link = link
    }

    var canSend: Bool {
        phase == .ready && link != nil && !isEmpty
    }

    var isEmpty: Bool {
        incoming.url == nil && incoming.text == nil && incoming.images.isEmpty
    }

    func read(_ items: [NSExtensionItem]) async {
        incoming = await Incoming.read(items)
        thumbnails = incoming.images.compactMap { Incoming.thumbnail($0.data) }
        phase = isEmpty ? .failed(String(localized: "There's nothing here pico can take: it takes pages, links, text and images.")) : .ready
        if incoming.title == nil, let url = incoming.url { await lookUpTitle(url) }
    }

    /// A link shared on its own (Chrome, most apps): its page's title, to show what it is.
    private func lookUpTitle(_ url: URL) async {
        let provider = LPMetadataProvider()
        provider.timeout = 5
        guard let title = try? await provider.startFetchingMetadata(for: url).title, !title.isEmpty,
              incoming.title == nil, phase == .ready || phase == .reading
        else { return }
        incoming.title = title
    }

    func tap(_ suggestion: String) {
        let said = comment.trimmingCharacters(in: .whitespacesAndNewlines)
        comment = said.isEmpty ? suggestion : "\(said). \(suggestion)"
    }

    /// Keep it, then send it. True once the share sheet can close (sent).
    func send() async {
        guard canSend, let link else { return }
        phase = .sending
        var share = Share(
            comment: comment.trimmingCharacters(in: .whitespacesAndNewlines),
            title: incoming.title,
            url: incoming.url,
            text: incoming.text
        )
        // On disk first: closing the share sheet, or the Mac not answering, loses nothing.
        if let queue {
            do {
                share = try queue.add(share, images: incoming.images)
            } catch {
                phase = .failed(String(localized: "Couldn't keep it on this iPhone: \(error.localizedDescription)"))
                return
            }
        } else if !incoming.images.isEmpty {
            phase = .failed(String(localized: "This build of pico can't keep images: it isn't signed with its App Group."))
            return
        }
        do {
            let signal = try await ShareSender.send(share, from: queue, to: link, client: "phone-share")
            // Kept a while as sent: the app shows it with its reply.
            share.signalId = signal
            try? queue?.save(share)
            phase = .sent
        } catch {
            guard let queue else {
                phase = .failed(error.message)
                return
            }
            if error.waits {
                phase = .saved(String(localized: "Saved on this iPhone. It goes to \(link.mac) the next time you open pico and it can reach the Mac."))
            } else {
                share.failure = error.message
                try? queue.save(share)
                phase = .refused(String(localized: "\(link.mac) said: \(error.message). It's kept in pico on this iPhone, to try again."))
            }
        }
    }
}
