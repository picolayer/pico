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
        XCTAssertTrue(app.staticTexts["Why is checkout failing?"].waitForExistence(timeout: 3))
        shot(app, "3-thinking")
        XCTAssertTrue(app.staticTexts.containing(NSPredicate(format: "label BEGINSWITH 'On it'")).firstMatch.waitForExistence(timeout: 5))
        XCTAssertFalse(app.keyboards.firstMatch.exists, "the keyboard goes down once it's sent")
        shot(app, "4-answered")

        // Typing, then a tap above the prompt: the keyboard goes, what you typed stays.
        prompt.tap()
        prompt.typeText("Half a thought")
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 3))
        app.staticTexts["Decide"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 3), "a tap outside the prompt closes the keyboard")
        XCTAssertEqual(prompt.value as? String, "Half a thought")
        // Return sends it, as Enter does on the Mac, and the keyboard goes.
        prompt.tap()
        prompt.typeText("\n")
        XCTAssertTrue(app.staticTexts["Half a thought"].waitForExistence(timeout: 3), "return sends")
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
    func testUrgentAlertsCanBeTurnedOffOrMadeToRingForMore() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data"]
        app.launch()
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 10))
        app.buttons["Settings"].tap()

        let ring = app.switches["Ring for Urgent Problems"]
        XCTAssertTrue(ring.waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Critical Alerts"].exists)
        shot(app, "13-urgent-alerts")
        // On by default; off, there's nothing more to choose.
        XCTAssertEqual(ring.value as? String, "1")
        XCTAssertTrue(app.buttons["Rings For"].exists || app.staticTexts["Rings For"].exists)
        ring.switches.firstMatch.tap()
        XCTAssertFalse(app.staticTexts["Rings For"].waitForExistence(timeout: 1))
        ring.switches.firstMatch.tap()
        XCTAssertTrue(app.staticTexts["Rings For"].waitForExistence(timeout: 5))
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
