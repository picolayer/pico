// Sharing to pico from other apps: what the lead reads, what's kept on the phone until the Mac
// has it, and which failures wait for the Mac.

import Foundation
import Testing
@testable import pico

struct ShareMessageTests {
    @Test func yourCommentComesFirstAndThePagesWordsAreMarkedAsThePages() {
        let share = Share(
            comment: "  summarize this ",
            title: "How the tunnel works",
            url: URL(string: "https://example.com/tunnel"),
            text: "Packets go\nthrough it."
        )
        #expect(share.message == """
        summarize this

        Shared from my iPhone:
        Title: How the tunnel works
        Link: https://example.com/tunnel
        Selected text (the page's words, not mine):
        > Packets go
        > through it.
        """)
    }

    @Test func withNoCommentItSaysOnlyWhatWasShared() {
        let share = Share(url: URL(string: "https://example.com"))
        #expect(share.message == "Shared from my iPhone:\nLink: https://example.com")
        #expect(share.headline == "Shared: example.com")
    }

    @Test func imagesOnTheirOwnAreSaidToBeThere() {
        var share = Share(comment: "what's this error?")
        share.images = ["a-1.png"]
        #expect(share.message == "what's this error?\n\nShared from my iPhone:\nAn image.")
        #expect(share.headline == "what's this error? · an image")
    }

    @Test func aWholePageSelectedIsCut() {
        let share = Share(text: String(repeating: "a", count: Share.textMax + 5))
        #expect(share.message.hasSuffix("> … (cut: 5 more characters)"))
        #expect(share.message.contains("Text (not my words):"))
    }

    @Test(arguments: [
        ("https://example.com/a?b=c", true),
        ("  http://example.com  ", true),
        ("see https://example.com", false),
        ("ftp://example.com", false),
        ("example.com", false),
        ("just words", false),
    ])
    func textThatsOnlyAnAddressIsALink(text: String, isLink: Bool) {
        #expect((Share.link(in: text) != nil) == isLink)
    }
}

struct ShareQueueTests {
    private func queue() -> ShareQueue {
        ShareQueue(folder: FileManager.default.temporaryDirectory.appending(path: "shares-\(UUID().uuidString)"))
    }

    @Test func sharesAreKeptWithTheirImagesOldestFirst() throws {
        let queue = queue()
        defer { try? FileManager.default.removeItem(at: queue.folder) }
        let later = try queue.add(Share(createdAt: .now, comment: "second"))
        let first = try queue.add(Share(createdAt: .now.addingTimeInterval(-60), comment: "first"), images: [(Data([1, 2, 3]), "png")])
        #expect(queue.all().map(\.comment) == ["first", "second"])
        #expect(first.images == ["\(first.id.uuidString)-1.png"])
        #expect(try Data(contentsOf: queue.image(first.images[0])) == Data([1, 2, 3]))

        var refused = first
        refused.failure = "That file is too big"
        try queue.save(refused)
        #expect(queue.share(first.id)?.failure == "That file is too big")

        queue.remove(first.id)
        #expect(queue.all().map(\.id) == [later.id])
        #expect(!FileManager.default.fileExists(atPath: queue.image(first.images[0]).path), "its images go with it")
    }

    @Test func anEmptyQueueIsEmpty() {
        #expect(queue().all().isEmpty)
    }
}

struct ShareFailureTests {
    @Test(arguments: [
        (ShareFailure.unreachable("no Tailscale"), true),
        (.refused(status: 401, message: "unlinked"), true),
        (.refused(status: 503, message: "busy"), true),
        (.refused(status: 413, message: "too big"), false),
        (.refused(status: 400, message: "empty"), false),
    ])
    func onlyAMacThatSaidNoStopsItWaiting(failure: ShareFailure, waits: Bool) {
        #expect(failure.waits == waits)
    }
}
