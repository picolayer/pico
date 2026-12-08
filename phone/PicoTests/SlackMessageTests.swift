// A Slack message on a card: Slack's emphasis as Markdown (as the Mac shows it,
// `ui/src/lib/linked.test.ts`), and a long one cut to its first lines.

import SwiftUI
import Testing
@testable import Pico

struct SlackMessageTests {
    @Test func slacksBoldAndStruckBecomeMarkdowns() {
        #expect(Inline.slack("• *Chunk-creation deadlocks:* Legacy tables") == "• **Chunk-creation deadlocks:** Legacy tables")
        #expect(Inline.slack("~never~ and _soon_") == "~~never~~ and _soon_")
        // Around code: Ben's message.
        #expect(Inline.slack("• *Relayed `core_id` / `#device-reset` labels:* Relayed") == "• **Relayed `core_id` / `#device-reset` labels:** Relayed")
        #expect(Inline.slack("*`errorlogs.transcript`:* Useless") == "**`errorlogs.transcript`:** Useless")
    }

    @Test func notEmphasisStaysAsItIs() {
        for plain in ["warning_report.py", "2 * 3 * 4 and 2*3*4", "`a *b* c`", "**already bold**", "https://x.io/*a*/b", "<https://x.io/~a~>"] {
            #expect(Inline.slack(plain) == plain, "\(plain)")
        }
    }

    @Test func itReadsAsBold() {
        let text = Inline.text(Inline.slack("*Fixed:* the deadlocks"))
        let bold = text.runs.first { $0.inlinePresentationIntent?.contains(.stronglyEmphasized) == true }
        #expect(bold.map { String(text[$0.range].characters) } == "Fixed:")
        #expect(!String(text.characters).contains("*"))
    }
}

@MainActor
@Suite(.serialized)
struct SlackMessageSnapshots {
    /// A long message: its first eight lines, Slack's bold as bold, and the button for the rest.
    @Test func aLongMessageShowsItsFirstLines() async throws {
        let said = (["Fixed:"] + (1...12).map { "• *Fix \($0):* done, with `core_id`" }).joined(separator: "\n")
        try await Snapshot.check("slack-message-long", dark: true, height: 420) {
            SlackMessage(text: said).padding()
        }
    }
}
