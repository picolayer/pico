// The last of what the Mac did first (docs/features.md): tables as a database prints them, a
// heading that repeats the title, a long question as a headline and points, Slack links for the
// Slack app (a DM with whoever wrote), a task's thread, Try Again, the card that answers you,
// links as chips while typing, and a pasted picture. The Mac's own cases where it has them.

import Foundation
import Testing
import UIKit
@testable import Pico

struct PrintedTableTests {
    @Test func psqlPrintsAHeaderOverARuleAndNoOuterPipes() throws {
        let psql = """
            Q1 rows per thing
             thing_id | user_id |       first_time       | note
            ----------+---------+------------------------+------
                50783 |    1973 | 2026-11-01 15:10:31+00 | late
                      |    1973 | 2026-11-01 15:12:56+00 |
            (2 rows)

            Q2 next
            """
        let blocks = MarkdownBlock.parse(psql)
        #expect(blocks.map(\.text).first == "Q1 rows per thing")
        guard case .table(let table) = try #require(blocks.dropFirst().first).kind else {
            Issue.record("not a table: \(blocks)")
            return
        }
        #expect(table.printed)
        #expect(table.header == ["thing_id", "user_id", "first_time", "note"])
        #expect(table.rows == [["50783", "1973", "2026-11-01 15:10:31+00", "late"], ["", "1973", "2026-11-01 15:12:56+00", ""]])
        #expect(table.aligns == [.trailing, .trailing, .leading, .leading], "numbers right-aligned, as the Mac")
        #expect(blocks.dropFirst(2).map(\.text) == ["(2 rows)", "Q2 next"])
    }

    @Test func mysqlBoxesIt() throws {
        let boxed = "+----+-------+\n| id | name  |\n+----+-------+\n|  1 | queue |\n+----+-------+"
        let blocks = MarkdownBlock.parse(boxed)
        #expect(blocks.count == 1)
        guard case .table(let table) = try #require(blocks.first).kind else {
            Issue.record("not a table: \(blocks)")
            return
        }
        #expect(table.header == ["id", "name"])
        #expect(table.rows == [["1", "queue"]])
        #expect(table.aligns == [.trailing, .leading])
    }

    @Test func aMarkdownTableIsStillOne() throws {
        let blocks = MarkdownBlock.parse("| a | b |\n|---|--:|\n| x | 1 |")
        guard case .table(let table) = try #require(blocks.first).kind else {
            Issue.record("not a table: \(blocks)")
            return
        }
        #expect(!table.printed)
        #expect(table.aligns == [.leading, .trailing])
    }
}

struct WithoutTitleTests {
    @Test func aFirstHeadingThatSaysTheTitleAgainGoes() {
        let doc = MarkdownBlock.parse("# T3 Code: what it is and how you could use it\n\nT3 Code is a control plane.")
        #expect(MarkdownBlock.withoutTitle(doc, "T3 Code: what it is and how you could use it").map(\.text) == ["T3 Code is a control plane."])
        #expect(MarkdownBlock.withoutTitle(doc, "t3 code — what it is, and how you could use it").count == 1, "case and punctuation aside")
        #expect(MarkdownBlock.withoutTitle(doc, "Something else").count == 2)
        #expect(MarkdownBlock.withoutTitle(doc, nil).count == 2)
        #expect(MarkdownView("# Bumped serde\n\nDone.", title: "Bumped serde").blocks.count == 1)
    }
}

struct LongQuestionTests {
    @Test func aLongQuestionIsAHeadlineAndAPointALine() {
        let q = "Which cleanup should I run on the staging database? (1) Delete the test orders older than 30 days, about 41,000 rows. (2) Archive them to S3 first, then delete them. (3) Leave them, and only vacuum."
        let split = Question.split(q)
        #expect(split.title == "Which cleanup should I run on the staging database?")
        #expect(split.rest == "(1) Delete the test orders older than 30 days, about 41,000 rows.\n(2) Archive them to S3 first, then delete them.\n(3) Leave them, and only vacuum.")
    }

    @Test func aShortOneStaysWhole() {
        #expect(Question.split("Retry the flaky test, or skip it for this release?") == ("Retry the flaky test, or skip it for this release?", nil))
        // Long, but its first sentence is too long to be a headline.
        let long = String(repeating: "word ", count: 40) + "end?"
        #expect(Question.split(long).rest == nil)
    }

    @Test func noQuestionMarkCutsAtTheFirstFullStop() {
        let q = "Pick a cleanup for the staging database. Deleting is quick, archiving keeps them, and vacuuming alone frees the least room."
        #expect(Question.split(q).title == "Pick a cleanup for the staging database.")
    }

    @Test func aDecisionSaysItsHeadlineThenWhy() throws {
        let decision = try #require(Brief.sample.needsYou.first { $0.decisionId == 14 })
        #expect(decision.headline == "Which cleanup should I run on the staging database?")
        #expect(decision.why?.hasSuffix("(3) Leave them, and only vacuum.\n\nStaging's disk is 92% full.") == true)
        let short = try #require(Brief.sample.needsYou.first { $0.decisionId == 12 })
        #expect(short.headline == short.question)
        #expect(short.why == short.context)
    }
}

struct SlackLinkTests {
    let team = "T0ACME"

    @Test func aMessageAThreadsReplyAChannelAndSomeone() {
        func app(_ s: String) -> String? { SlackLink.app(URL(string: s)!, team: team)?.absoluteString }
        #expect(app("https://acme.slack.com/archives/C123/p1764666000000100") == "slack://channel?team=T0ACME&id=C123&message=1764666000.000100")
        #expect(app("https://acme.slack.com/archives/C123/p1764666000000200?thread_ts=1764666000.000100")
            == "slack://channel?team=T0ACME&id=C123&message=1764666000.000200&thread_ts=1764666000.000100")
        #expect(app("https://acme.slack.com/archives/C123") == "slack://channel?team=T0ACME&id=C123")
        #expect(app("https://acme.slack.com/team/U0SAM") == "slack://user?team=T0ACME&id=U0SAM", "a DM with them")
        #expect(app("https://github.com/example/pico/pull/12") == nil)
        #expect(app("https://acme.slack.com/apps") == nil)
    }

    @Test func whoWroteItAndWhere() {
        let source = CardSource(via: "slack", url: "https://acme.slack.com/archives/C1/p1", place: "#releases", from: "Sam", fromId: "U0SAM", channel: "C1")
        let places = SlackLink.places(source)
        #expect(places.person?.absoluteString == "https://acme.slack.com/team/U0SAM")
        #expect(places.place?.absoluteString == "https://acme.slack.com/archives/C1")
        let noLink = CardSource(via: "slack", url: nil, place: "DM", from: "Sam", fromId: "U0SAM")
        #expect(SlackLink.places(noLink).person == nil, "no workspace to find them in")
    }

    @MainActor
    @Test func theWorkspaceIsAskedOnce() async {
        let model = AppModel.preview()
        let url = URL(string: "https://example.slack.com/team/U0SAM")!
        #expect(await model.slackApp(url)?.absoluteString == "slack://user?team=T0EXAMPLE&id=U0SAM")
        #expect(model.slackTeam == "T0EXAMPLE")
        #expect(await model.slackApp(URL(string: "https://example.com/team/U1")!) == nil)
    }
}

struct TaskThreadTests {
    @Test func theThreadIsTheWorkInItsSituationOldestFirst() throws {
        let brief = Brief.sample
        let timeline = try #require(brief.task(32))
        #expect(brief.thread(of: timeline).map(\.taskId) == [29, 32])
        let alone = try #require(brief.task(31))
        #expect(brief.thread(of: alone).map(\.taskId) == [31])
    }

    @Test func aTaskSaysItsSituation() throws {
        let task = try Wire.decoder.decode(TaskLine.self, from: Data(#"""
            {"task_id":3,"situation_id":7,"title":"t","status":"running","summary":null,"repo":"/r","last_activity_at":"2026-12-07T10:00:00Z","signal_id":null,"line":"t3","unverified":false}
            """#.utf8))
        #expect(task.situationId == 7)
    }
}

@MainActor
struct TryAgainTests {
    @Test func aFailedActionCanBeTriedAgainWhileItsWhatsShown() async throws {
        let model = AppModel(link: nil)
        var ran = 0
        let ok = await model.perform("Couldn't start it") { _ in ran += 1 }
        #expect(!ok)
        #expect(model.problem == "Not connected to your Mac right now.")
        let again = try #require(model.tryAgain, "the alert offers Try Again")
        await again()
        #expect(ran == 0, "still not connected: it didn't run")
        #expect(model.tryAgain != nil, "and it can be tried again")
        model.problem = "Something else"
        #expect(model.tryAgain == nil, "not when what's shown is about something else")
    }
}

@MainActor
struct AnsweringCardTests {
    @Test func aCardAnsweringWhatYouAskedComesUpOnce() async throws {
        let model = AppModel.preview()
        await model.say("Why is checkout failing?")
        let signal = try #require(model.requests.last?.signal)
        var brief = Brief.sample
        var answer = brief.cards[0]
        answer.id = 50
        answer.signalId = signal
        brief.cards.append(answer)
        model.apply(.brief(brief))
        #expect(model.answering == .card(50))

        model.answering = nil
        model.apply(.brief(brief))
        #expect(model.answering == nil, "once: it's been up")

        var other = brief
        var unrelated = brief.cards[0]
        unrelated.id = 51
        unrelated.signalId = signal + 1
        other.cards.append(unrelated)
        model.apply(.brief(other))
        #expect(model.answering == nil, "not one answering something else")
    }
}

struct LinkChipTests {
    @Test func linksYouveTypedOnPastAreChipsOnce() {
        let text = "see https://github.com/example/storefront/pull/518 and https://docs.rs/serde. Also https://github.com/example/storefront/pull/518 "
        #expect(LinksStrip.links(in: text) == ["https://github.com/example/storefront/pull/518", "https://docs.rs/serde"])
        #expect(LinksStrip.links(in: "look at https://exa").isEmpty, "one being typed isn't whole yet")
        #expect(LinksStrip.links(in: "no links here").isEmpty)
    }
}

@MainActor
struct PasteTests {
    @Test func aCopiedPictureAttachesAsItWasCopied() throws {
        let board = UIPasteboard.withUniqueName()
        defer { UIPasteboard.remove(withName: board.name) }
        let image = UIGraphicsImageRenderer(size: CGSize(width: 8, height: 8)).image { ctx in
            UIColor.red.setFill()
            ctx.fill(CGRect(x: 0, y: 0, width: 8, height: 8))
        }
        board.image = image
        let one = AddMenu.pictures(on: board)
        #expect(one.count == 1)
        #expect(one.first?.type.hasPrefix("image/") == true)
        #expect(one.first.map { UIImage(data: $0.data) != nil } == true)

        board.images = [image, image]
        #expect(AddMenu.pictures(on: board).map(\.type) == ["image/jpeg", "image/jpeg"])

        board.string = "just text"
        #expect(AddMenu.pictures(on: board).isEmpty)
    }
}

struct LineBreakTests {
    @Test func aWriteUpEndingInBrEndsWithItsLastParagraph() {
        let doc = MarkdownBlock.parse("After merge, everyone needs to run `make env` once.\n\n<br>\n")
        #expect(doc.map(\.text) == ["After merge, everyone needs to run `make env` once."], "as the Mac")
        #expect(MarkdownBlock.parse("Done.\n\n<br/>\n<BR />").count == 1)
    }

    @Test func brInTextIsALineBreakButNotInCode() {
        #expect(String(Inline.text("one<br>two").characters) == "one\ntwo")
        #expect(String(Inline.text("Done.<br>").characters) == "Done.")
        #expect(String(Inline.text("use `<br>` here").characters) == "use <br> here")
    }
}
