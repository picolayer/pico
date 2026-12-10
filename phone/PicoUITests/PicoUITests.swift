// The app on a simulated iPhone: every screen with made-up data (screenshots kept in the test
// results), and linking to a real daemon when one is given (`PICO_LINK`, the code's link from
// a daemon run with `PICO_TAILNET_ADDRESS=::1`; pass it as `TEST_RUNNER_PICO_LINK`).

import XCTest

final class PicoUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func shot(_ app: XCUIApplication, _ name: String) {
        let attachment = XCTAttachment(screenshot: app.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    @MainActor
    func testEveryScreenWithSampleData() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data"]
        app.launch()

        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 10))
        shot(app, "1-cards")

        // The prompt is right there: ask, and what it's doing about it shows over it.
        let prompt = app.descendants(matching: .any)["prompt"]
        XCTAssertTrue(prompt.exists)
        prompt.tap()
        prompt.typeText("Why is checkout failing?")
        shot(app, "2-typing")
        app.buttons["prompt-send"].tap()
        // It waits a few seconds, to take back, then goes.
        XCTAssertTrue(app.buttons["saying"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["Why is checkout failing?"].waitForExistence(timeout: 10))
        shot(app, "3-thinking")
        XCTAssertTrue(app.staticTexts.containing(NSPredicate(format: "label BEGINSWITH 'On it'")).firstMatch.waitForExistence(timeout: 5))
        XCTAssertFalse(app.keyboards.firstMatch.exists, "the keyboard goes down once it's sent")
        shot(app, "4-answered")

        // Typing, then a tap above the prompt: the keyboard goes, what you typed stays.
        prompt.tap()
        prompt.typeText("Half a thought")
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 3))
        app.buttons["tab-cards"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 3), "a tap outside the prompt closes the keyboard")
        XCTAssertEqual(prompt.value as? String, "Half a thought")
        // Return sends it, as Enter does on the Mac, and the keyboard goes.
        prompt.tap()
        prompt.typeText("\n")
        XCTAssertTrue(app.staticTexts["Half a thought"].waitForExistence(timeout: 10), "return sends (after its seconds to take back)")
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 3), "the keyboard goes once it's sent")

        app.staticTexts["Retry the flaky test, or skip it for this release?"].tap()
        XCTAssertTrue(app.descendants(matching: .any)["prompt"].waitForExistence(timeout: 5))
        shot(app, "5-decision")
        app.buttons["Weigh “Retry it”"].tap()
        shot(app, "6-weigh")
        app.buttons["Done"].tap()
        app.navigationBars.buttons.element(boundBy: 0).tap()

        app.staticTexts["Reply to Sam about the deploy window"].tap()
        XCTAssertTrue(app.buttons["Send"].waitForExistence(timeout: 5))
        shot(app, "7-card-reply")
        app.navigationBars.buttons.element(boundBy: 0).tap()

        let row = app.staticTexts["Error rate up on checkout"]
        row.swipeLeft()
        shot(app, "8-swipe-done")
        // A tap elsewhere closes the swipe (and does nothing else).
        app.buttons["tab-cards"].tap()

        app.buttons["tab-tasks"].tap()
        shot(app, "9-tasks")
        app.buttons["tab-history"].tap()
        shot(app, "10-history")
        app.buttons["tab-chat"].tap()
        shot(app, "11-chat")
        app.buttons["Settings"].tap()
        shot(app, "12-settings")
    }

    @MainActor
    func testTheLinkScreen() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-unlinked"]
        app.launch()
        XCTAssertTrue(app.staticTexts["Link your Mac"].waitForExistence(timeout: 10))
        shot(app, "0-link")
    }

    /// Links to a real daemon over the network, then sees it live.
    @MainActor
    func testLinkingToADaemon() throws {
        guard let link = ProcessInfo.processInfo.environment["PICO_LINK"].flatMap(URL.init(string:)) else {
            throw XCTSkip("no daemon to link to (PICO_LINK)")
        }
        let app = XCUIApplication()
        app.launchArguments = ["-unlinked"]
        app.launch()
        XCTAssertTrue(app.staticTexts["Link your Mac"].waitForExistence(timeout: 10))
        app.open(link)
        let open = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["Open"]
        if open.waitForExistence(timeout: 3) { open.tap() }
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 15), "linked")
        shot(app, "13-linked")
        let field = app.descendants(matching: .any)["prompt"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText("Hello from the phone")
        app.buttons["prompt-send"].tap()
        XCTAssertTrue(app.staticTexts["Hello from the phone"].waitForExistence(timeout: 5))
        sleep(3)
        shot(app, "14-request-live")
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.staticTexts["Status, Connected"].waitForExistence(timeout: 10))
        shot(app, "15-settings-live")
    }
}

/// What the iPhone gained from the Mac (docs/features.md), tapped through with made-up data;
/// each step's screenshot is kept in the test results.
final class ParityUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func shot(_ app: XCUIApplication, _ name: String) {
        let attachment = XCTAttachment(screenshot: app.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    @MainActor
    private func launch(_ arguments: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data"] + arguments
        app.launch()
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 10))
        return app
    }

    @MainActor
    func testThePromptsShieldSuggestionsAndReplies() throws {
        let app = launch()

        // The shield: what work may do without asking.
        app.buttons["access"].tap()
        // Each choice says what it means under its name.
        let fullAccess = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Full Access'")).firstMatch
        XCTAssertTrue(fullAccess.waitForExistence(timeout: 5))
        shot(app, "p1-access-menu")
        fullAccess.tap()
        let full = app.buttons.matching(NSPredicate(format: "identifier == 'access' AND label CONTAINS 'Full Access'")).firstMatch
        XCTAssertTrue(full.waitForExistence(timeout: 5), "the shield says so")

        // @ and a name: Slack's people, taken as the Mac sends them.
        let prompt = app.descendants(matching: .any)["prompt"]
        prompt.tap()
        prompt.typeText("ask @sa")
        let sam = app.buttons["suggestion-Sam Lee"]
        XCTAssertTrue(sam.waitForExistence(timeout: 5))
        shot(app, "p2-suggestions")
        sam.tap()
        XCTAssertEqual(prompt.value as? String, "ask Sam Lee (@sam on Slack) ")
        prompt.typeText("to check")
        prompt.typeText("\n")
        XCTAssertTrue(app.staticTexts["ask Sam Lee (@sam on Slack) to check"].waitForExistence(timeout: 5))

        // Ask or reply on a card's menu: the prompt replies to it.
        // (One near the top: what you just asked sits over the bottom of the list.)
        app.staticTexts["Error rate up on checkout"].press(forDuration: 1.0)
        XCTAssertTrue(app.buttons["Ask or Reply…"].waitForExistence(timeout: 5))
        app.buttons["Ask or Reply…"].tap()
        XCTAssertTrue(app.descendants(matching: .any)["reply-pill"].waitForExistence(timeout: 5))
        shot(app, "p3-replying")
        prompt.tap()
        prompt.typeText("open the PR too")
        prompt.typeText("\n")
        XCTAssertTrue(app.staticTexts["Re: Error rate up on checkout"].waitForExistence(timeout: 5))
        shot(app, "p4-reply-sent")
    }

    @MainActor
    func testCardsQuarantineReactionsAndProjects() throws {
        let app = launch()

        // Most urgent first, with what looks like an attack last.
        XCTAssertTrue(app.buttons["inbox-display"].exists)
        app.swipeUp()
        XCTAssertTrue(app.staticTexts["Quarantine"].waitForExistence(timeout: 5))
        shot(app, "c1-quarantine-group")

        // Out of quarantine.
        app.staticTexts["“IT” asks for the AWS root keys"].tap()
        XCTAssertTrue(app.buttons["Not an attack"].waitForExistence(timeout: 5))
        shot(app, "c2-quarantine")
        app.buttons["Not an attack"].tap()
        XCTAssertTrue(app.buttons["Not an attack"].waitForNonExistence(timeout: 3))
        app.navigationBars.buttons.element(boundBy: 0).tap()

        // Sent, then taken back in the seconds before it goes: the card is back with what you wrote.
        app.swipeDown()
        app.staticTexts["Reply to Sam about the deploy window"].tap()
        let draft = app.textViews["reply-draft"].exists ? app.textViews["reply-draft"] : app.textFields["reply-draft"]
        XCTAssertTrue(draft.waitForExistence(timeout: 5))
        app.buttons["Send"].firstMatch.tap()
        // No "are you sure": back to the list (the next card doesn't open unless you turn that
        // on), the card folded into one line where it was, to take back.
        let takeBack = app.buttons["Undo: sent to Sam in #releases"]
        XCTAssertTrue(takeBack.waitForExistence(timeout: 5), "on its way, as a line where it was, with Undo")
        XCTAssertFalse(app.buttons["React ✅"].exists, "the list, not Sam's card")
        shot(app, "c2b-sending")
        takeBack.tap()
        XCTAssertTrue(takeBack.waitForNonExistence(timeout: 3))
        let sam = app.staticTexts["Reply to Sam about the deploy window"]
        XCTAssertTrue(sam.waitForExistence(timeout: 5), "Sam's card is back")
        sam.tap()
        XCTAssertTrue(app.buttons["React ✅"].waitForExistence(timeout: 5))

        // ✅ instead of a reply: the card goes, back to the list.
        app.buttons["React ✅"].tap()
        app.buttons["React ✅ as You"].tap()
        XCTAssertTrue(app.buttons["React ✅"].waitForNonExistence(timeout: 5))
        XCTAssertTrue(sam.waitForNonExistence(timeout: 5))

        // Into another project, from the menu.
        app.staticTexts["Error rate up on checkout"].press(forDuration: 1.0)
        app.buttons["Move To"].tap()
        XCTAssertTrue(app.buttons["pico"].waitForExistence(timeout: 5))
        shot(app, "c3-move-to")
        app.buttons["pico"].tap()

        // By project instead.
        app.buttons["inbox-display"].tap()
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Group By'")).firstMatch.tap()
        app.buttons["Project"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["production, 1"].firstMatch.waitForExistence(timeout: 5) || app.staticTexts["pico, 2"].firstMatch.exists)
        shot(app, "c4-by-project")
    }

    @MainActor
    func testADecisionAnsweredInYourWords() throws {
        let app = launch()
        app.staticTexts["Let the worker read the cart service's logs?"].tap()
        XCTAssertTrue(app.staticTexts["$ aws logs tail /ecs/cart --since 2h"].waitForExistence(timeout: 5))
        shot(app, "d1-permission")
        let field = app.descendants(matching: .any)["prompt"]
        field.tap()
        field.typeText("only the last hour")
        app.buttons["prompt-send"].tap()
        // Answered: it's gone, back on the list.
        XCTAssertTrue(app.staticTexts["Let the worker read the cart service's logs?"].waitForNonExistence(timeout: 5))
    }

    @MainActor
    func testALongQuestionStepsTogetherAndATasksThread() throws {
        let app = launch()

        // A long question: its first sentence as the headline, a point a line under it.
        app.staticTexts["Which cleanup should I run on the staging database?"].tap()
        XCTAssertTrue(app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH '(1) Delete the test orders'")).firstMatch.waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Staging's disk is 92% full."].exists)
        shot(app, "t1-long-question")
        app.navigationBars.buttons.element(boundBy: 0).tap()

        // Two steps, ticked, done in one go.
        app.staticTexts["Error rate up on checkout"].tap()
        let rollBack = app.buttons["Pick “Roll back the 14:02 deploy”"]
        for _ in 0..<4 where !rollBack.isHittable { app.swipeUp() }
        rollBack.tap()
        app.buttons["Pick “Scale out the cart service”"].tap()
        XCTAssertFalse(app.buttons["Pick “Open the dashboard”"].exists, "a page to open isn't done with others")
        let together = app.buttons["steps-together"]
        XCTAssertTrue(together.waitForExistence(timeout: 5))
        XCTAssertEqual(together.label, "Do These 2")
        shot(app, "t2-steps-picked")
        together.tap()
        XCTAssertTrue(together.waitForNonExistence(timeout: 5))
        XCTAssertEqual(app.buttons.matching(NSPredicate(format: "label CONTAINS 'Started'")).count, 2)
        shot(app, "t3-steps-started")
        app.navigationBars.buttons.element(boundBy: 0).tap()

        // `t32` in what Pico said: the task over the chat, with its thread.
        app.buttons["tab-chat"].tap()
        let link = app.links["t32"]
        XCTAssertTrue(link.waitForExistence(timeout: 5))
        link.tap()
        XCTAssertTrue(app.staticTexts["Thread"].waitForExistence(timeout: 5))
        shot(app, "t4-task-peek")
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Rotate the staging keys'")).firstMatch.tap()
        XCTAssertTrue(app.staticTexts["Needs access to the staging vault"].waitForExistence(timeout: 5), "the other task in the thread, in full")
        shot(app, "t5-thread-task")
    }

    @MainActor
    func testHistoryUsageAndSettings() throws {
        let app = launch()

        // A thing from history, in full.
        app.buttons["tab-history"].tap()
        app.staticTexts["Squash or merge the release PR?"].tap()
        XCTAssertTrue(app.staticTexts["What the work did"].waitForExistence(timeout: 5))
        shot(app, "s1-history-detail")
        app.navigationBars.buttons.element(boundBy: 0).tap()
        app.buttons["tab-cards"].tap()

        // How much usage is left: a ring around the gear, and Settings → Usage.
        XCTAssertTrue((app.buttons["Settings"].value as? String)?.hasSuffix("% used") == true, "how much is used, by default")
        app.buttons["Settings"].tap()
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Usage'")).firstMatch.tap()
        XCTAssertTrue(app.staticTexts["5-hour"].firstMatch.waitForExistence(timeout: 5))
        shot(app, "s2-usage")
        app.navigationBars["Usage"].buttons["BackButton"].tap()

        // Settings' pages.
        for page in ["Appearance", "Connectors", "Contexts", "Learned"] {
            app.buttons[page].tap()
            XCTAssertTrue(app.navigationBars[page].waitForExistence(timeout: 5))
            shot(app, "s3-\(page.lowercased())")
            app.navigationBars[page].buttons["BackButton"].tap()
        }

        // Developer mode: ids on everything.
        let developer = app.switches["developer-mode"]
        for _ in 0..<4 where !developer.isHittable { app.swipeUp() }
        developer.coordinate(withNormalizedOffset: CGVector(dx: 0.92, dy: 0.5)).tap()
        XCTAssertEqual(developer.value as? String, "1")
        app.buttons["Done"].tap()
        let serde = app.staticTexts["Bumped serde to 1.0.229"]
        for _ in 0..<4 where !(serde.exists && serde.isHittable) { app.swipeUp() }
        serde.tap()
        XCTAssertTrue(app.staticTexts["Id c4"].waitForExistence(timeout: 5))
        shot(app, "s4-developer-ids")
    }

    @MainActor
    /// Settings → Contexts → Time Zone, as on the Mac: the Mac's until you choose one, found by name.
    func testTheTimeZoneIsTheMacsUntilYouChooseOne() throws {
        let app = launch()
        app.buttons["Settings"].tap()
        app.buttons["Contexts"].tap()
        let zone = app.buttons["settings-time-zone"]
        XCTAssertTrue(zone.waitForExistence(timeout: 5))
        XCTAssertTrue(zone.label.contains("This Mac's"), zone.label)
        zone.tap()
        XCTAssertTrue(app.buttons["time-zone-mac"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["time-zone-mac"].label.contains("Europe/Kyiv"))
        shot(app, "s5-time-zones")
        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("Tokyo")
        app.buttons["time-zone-Asia/Tokyo"].tap()
        XCTAssertTrue(zone.waitForExistence(timeout: 5), "back on Contexts")
        XCTAssertTrue(zone.label.contains("Asia/Tokyo"), zone.label)
        shot(app, "s5-time-zone-chosen")
    }

    @MainActor
    /// The app icon: a style, then its colour (the accent, or one of its own); a style with its own
    /// colours has none to pick. And Pico in the Dynamic Island, on or off.
    func testAppIconsAndTheIsland() throws {
        // As if never chosen (a run before this one chose one): the build's own.
        let app = launch(["-appearance.icon", "none"])
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        /// iOS says the icon changed, in an alert of its own.
        func iconChanged() {
            if springboard.alerts.buttons["OK"].waitForExistence(timeout: 5) { springboard.alerts.buttons["OK"].tap() }
        }
        app.buttons["Settings"].tap()
        app.buttons["Appearance"].tap()
        XCTAssertTrue(app.navigationBars["Appearance"].waitForExistence(timeout: 5))
        // The icons are under the theme, the layout, the accent and the priorities.
        for _ in 0..<3 where !(app.buttons["icon-neon"].exists && app.buttons["icon-neon"].isHittable) { app.swipeUp() }
        XCTAssertTrue(app.buttons["icon-blueprint-3d"].isSelected, "a Debug build's own")

        app.buttons["icon-neon"].tap()
        iconChanged()
        XCTAssertTrue(app.buttons["icon-neon"].isSelected)
        let colours = app.descendants(matching: .any)["icon-colours"]
        let pink = colours.buttons["Pink"]
        XCTAssertTrue(pink.waitForExistence(timeout: 5))
        pink.tap()
        iconChanged()
        XCTAssertTrue(pink.isSelected)
        shot(app, "s5-app-icon")

        app.buttons["icon-metal"].tap()
        iconChanged()
        XCTAssertFalse(colours.exists, "the metal has its own colours")

        let island = app.switches["island"]
        for _ in 0..<3 where !island.isHittable { app.swipeUp() }
        XCTAssertEqual(island.value as? String, "1")
        island.coordinate(withNormalizedOffset: CGVector(dx: 0.92, dy: 0.5)).tap()
        XCTAssertEqual(island.value as? String, "0")
        island.coordinate(withNormalizedOffset: CGVector(dx: 0.92, dy: 0.5)).tap()
    }

    /// Settings → Appearance → Layout: Now and Threads. Now is the inbox with the work over it;
    /// Threads lists every thread, and one opens whole, its cards opening in turn. A card's page
    /// shows what came before it in its thread.
    @MainActor
    func testNowAndThreads() throws {
        let app = launch()
        /// Whatever shows `text` (a row reads as one, its texts together).
        func showing(_ text: String) -> XCUIElement {
            app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@", text)).firstMatch
        }
        XCTAssertFalse(app.buttons["tab-threads"].exists, "the tabs, by default")
        app.buttons["Settings"].tap()
        app.buttons["Appearance"].tap()
        XCTAssertTrue(app.navigationBars["Appearance"].waitForExistence(timeout: 5))
        app.buttons["Now and Threads"].tap()
        shot(app, "t1-layout")
        app.navigationBars["Appearance"].buttons["BackButton"].tap()
        app.buttons["Done"].tap()

        // Now: the inbox, and the work going on over it.
        XCTAssertTrue(app.buttons["tab-threads"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["tab-tasks"].exists)
        let working = app.buttons["working-strip"]
        XCTAssertTrue(working.waitForExistence(timeout: 5))
        shot(app, "t2-now")

        // Its work line shows the threads with work going on.
        working.tap()
        XCTAssertTrue(app.buttons["thread-filter-working"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["thread-filter-working"].isSelected)
        XCTAssertTrue(showing("Rotate the staging keys").waitForExistence(timeout: 5))
        XCTAssertFalse(showing("Friday's deploy").exists)
        app.buttons["thread-filter-all"].tap()
        XCTAssertTrue(showing("Friday's deploy").waitForExistence(timeout: 5))
        shot(app, "t3-threads")

        // A thread, whole: the decision you made, then the card up now, which opens.
        showing("Friday's deploy").tap()
        XCTAssertTrue(showing("Squash or merge the release PR?").waitForExistence(timeout: 5))
        XCTAssertTrue(showing("Up now").exists)
        shot(app, "t4-thread")
        showing("Reply to Sam about the deploy window").tap()
        XCTAssertTrue(app.buttons["Send"].waitForExistence(timeout: 5))

        // Its page: what came before it, and the way back to the whole thread.
        let earlier = app.descendants(matching: .any)["earlier-in-thread"]
        for _ in 0..<6 where !(earlier.exists && earlier.isHittable) { app.swipeUp() }
        XCTAssertTrue(earlier.exists)
        XCTAssertTrue(showing("Squash or merge the release PR?").exists, "the decision before this card")
        shot(app, "t5-earlier")
        // To the end, clear of the bar of buttons under it, and settled.
        app.swipeUp()
        app.swipeUp()
        sleep(1)
        app.buttons["open-thread"].tap()
        XCTAssertTrue(showing("Friday's deploy").waitForExistence(timeout: 5))
    }

    /// Settings says how to put Pico on the Action button and the Camera Control, and lists its
    /// shortcuts.
    @MainActor
    func testButtonsAndShortcutsSayHowToSetThemUp() throws {
        let app = launch()
        app.buttons["Settings"].tap()
        app.buttons["settings-buttons"].tap()
        XCTAssertTrue(app.navigationBars["Buttons and Shortcuts"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Action button"].exists)
        XCTAssertTrue(app.staticTexts["Camera Control"].exists)
        for _ in 0..<4 where !app.staticTexts["Tell Pico"].isHittable { app.swipeUp() }
        XCTAssertTrue(app.staticTexts["Tell Pico"].exists)
        XCTAssertTrue(app.staticTexts["What Needs Me"].exists)
        shot(app, "s6-buttons")
    }
}
