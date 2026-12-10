// Threads as the Mac sends them (`GET /v1/threads`, `GET /v1/threads/{key}`): every kind of
// entry, and which threads each filter and search lets through.

import Foundation
import Testing
@testable import Pico

struct ThreadTests {
    @Test func aThreadAndEveryKindOfEntryDecode() throws {
        let thread = try Wire.decoder.decode(PicoThread.self, from: Data(#"""
        {"summary":{"key":"m871","title":"Why is checkout failing?","project":"storefront","state":"needs_you","from":"you","with":null,
                    "latest":"Error rate up on checkout","started_at":"2026-12-09T09:00:00Z","updated_at":"2026-12-09T09:30:00.5Z",
                    "open":["c5","d12"],"tasks":[9]},
         "entries":[
           {"type":"you","key":"m871","at":"2026-12-09T09:00:00Z","text":"Why is checkout failing?"},
           {"type":"pico","at":"2026-12-09T09:01:00Z","text":"Looking."},
           {"type":"slack","key":"s4","at":"2026-12-09T09:02:00Z","from":"Sam","place":"#releases","text":"Same here","url":"https://example.slack.com/archives/C1/p1"},
           {"type":"slack","key":"s5","at":"2026-12-09T09:02:30Z","from":"Ana","place":"DM","text":"No link","url":null},
           {"type":"task","at":"2026-12-09T09:03:00Z","task_id":9,"title":"Find the cause","status":"awaiting_decision","summary":null},
           {"type":"card","key":"d12","at":"2026-12-09T09:10:00Z","title":"Roll back?","outcome":"Chose “roll back”"},
           {"type":"card","key":"c5","at":"2026-12-09T09:20:00Z","title":"Error rate up","outcome":null},
           {"type":"note","at":"2026-12-09T09:30:00Z","text":"Merged into another thread"},
           {"type":"something_new","at":"2026-12-09T09:31:00Z"}
         ]}
        """#.utf8))
        let s = thread.summary
        #expect(s.key == "m871" && s.state == .needsYou && s.from == .you && s.with == nil && s.project == "storefront")
        #expect(s.open == ["c5", "d12"] && s.tasks == [9])
        #expect(s.updatedAt > s.startedAt)
        #expect(thread.entries.count == 9)
        guard case .you(let key, _, let text) = thread.entries[0] else { Issue.record("you"); return }
        #expect(key == "m871" && text == "Why is checkout failing?")
        guard case .pico(_, "Looking.") = thread.entries[1] else { Issue.record("pico"); return }
        guard case .slack("s4", _, "Sam", "#releases", "Same here", let url) = thread.entries[2] else { Issue.record("slack"); return }
        #expect(url == "https://example.slack.com/archives/C1/p1")
        guard case .slack(_, _, "Ana", "DM", _, nil) = thread.entries[3] else { Issue.record("slack without a link"); return }
        guard case .task(_, 9, "Find the cause", .awaitingDecision, nil) = thread.entries[4] else { Issue.record("task"); return }
        guard case .card("d12", _, _, "Chose “roll back”") = thread.entries[5] else { Issue.record("a decision answered"); return }
        guard case .card("c5", _, "Error rate up", nil) = thread.entries[6] else { Issue.record("a card up"); return }
        guard case .note(_, "Merged into another thread") = thread.entries[7] else { Issue.record("note"); return }
        // A kind this build doesn't know: a line, not a thread that won't open.
        guard case .note(_, "") = thread.entries[8] else { Issue.record("unknown"); return }

        #expect(thread.entries.map(\.key) == ["m871", nil, "s4", "s5", "t9", "d12", "c5", nil, nil])
        // What came before a card: everything up to it, oldest first.
        #expect(thread.earlier(than: "c5").map(\.key) == ["m871", nil, "s4", "s5", "t9", "d12"])
        #expect(thread.earlier(than: "m871").isEmpty, "first in its thread")
        #expect(thread.earlier(than: "c99").isEmpty, "not in it")
        #expect(thread.has("t9") && thread.has("m871") && !thread.has("c99"))

        // And back, as the Mac sends it.
        let again = try Wire.decoder.decode(PicoThread.self, from: Wire.encoder.encode(thread))
        #expect(again.entries.prefix(8) == thread.entries.prefix(8))
    }

    @Test func aListOfThreadsFromSlackDecodes() throws {
        let list = try Wire.decoder.decode([ThreadSummary].self, from: Data(#"""
        [{"key":"s4","title":"Deploy window","project":null,"state":"working","from":"slack","with":"Sam","latest":"Working on it",
          "started_at":"2026-12-09T09:00:00Z","updated_at":"2026-12-09T09:00:00Z","open":[],"tasks":[]},
         {"key":"t3","title":"Rotate keys","project":"ops","state":"done","from":"pico","with":null,"latest":"Done",
          "started_at":"2026-12-08T09:00:00Z","updated_at":"2026-12-08T10:00:00Z","open":[],"tasks":[3]}]
        """#.utf8))
        #expect(list.map(\.from) == [.slack, .pico])
        #expect(list[0].with == "Sam" && list[0].state == .working && list[0].project == nil)
        #expect(list[1].state == .done && list[1].tasks == [3])
    }

    @Test func eachFilterLetsThroughItsThreadsNewestFirst() {
        let threads = PicoThread.samples.map(\.summary).shuffled()
        func keys(_ filter: ThreadFilter, _ query: String = "") -> [String] {
            ThreadSummary.matching(query, filter: filter, in: threads).map(\.key)
        }
        #expect(keys(.all) == ["m1", "t31", "m0", "s1", "t29", "s0"], "newest activity first")
        #expect(keys(.needsYou) == ["m1", "t31", "s1"])
        #expect(keys(.working) == ["t29"])
        #expect(keys(.done) == ["m0", "s0"])
        #expect(keys(.fromMe) == ["m1", "m0"])
        #expect(keys(.fromOthers) == ["s1", "s0"], "from people in Slack, not Pico's own")
        // Every word, in the title or the latest line, whatever the case.
        #expect(keys(.all, "CHECKOUT") == ["m1", "t31"])
        #expect(keys(.all, "sam window") == ["s1"])
        #expect(keys(.all, "vault") == ["t29"])
        #expect(keys(.done, "checkout").isEmpty)
        #expect(keys(.all, "   ") == keys(.all))
    }

    @Test func aCardInAThreadOpensItselfWhileUpAndItsHistoryOnceHandled() {
        #expect(ThreadEntryView.route("c5", up: true) == .card(5))
        #expect(ThreadEntryView.route("d12", up: true) == .decision(12))
        #expect(ThreadEntryView.route("c5", up: false) == .history("c5"))
        #expect(ThreadEntryView.route("d9", up: false) == .history("d9"))
        #expect(ThreadEntryView.route("x", up: true) == nil)
    }
}
