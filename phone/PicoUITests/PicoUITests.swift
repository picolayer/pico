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
    func testTheLinkScreen() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-unlinked"]
        app.launch()
        XCTAssertTrue(app.staticTexts["Link your Mac"].waitForExistence(timeout: 10))
        shot(app, "0-link")
    }

    /// The Action button, Camera Control, the controls and Siri open Pico as these links do:
    /// home, ready to type; or on the camera.
    @MainActor
    func testOpeningOnThePromptOrTheCamera() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data"]
        app.resetAuthorizationStatus(for: .camera)
        app.launch()
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 10))

        // From a card's page, too: back home, to the prompt.
        app.staticTexts["Reply to Sam about the deploy window"].tap()
        XCTAssertTrue(app.buttons["Send"].waitForExistence(timeout: 5))
        open(app, "pico://ask")
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "ready to type")
        XCTAssertTrue(app.buttons["tab-cards"].exists, "back home")
        shot(app, "16-ask")

        open(app, "pico://camera")
        let allow = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["kTCCServiceCamera-allow-button"].firstMatch
        if allow.waitForExistence(timeout: 4) { allow.tap() }
        // The camera (a stand-in in newer Simulators), or, with none, a photo from the library.
        let shutter = app.buttons["PhotoCapture"]
        let noCamera = app.buttons["choose-photo"]
        XCTAssertTrue(shutter.waitForExistence(timeout: 10) || noCamera.exists, "the camera opens")
        shot(app, "17-camera")
        if shutter.exists {
            app.buttons["DismissButton"].tap()
        } else {
            app.buttons["Cancel"].tap()
        }
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 5), "closed, back home")
    }

    /// A photo taken on the Lock Screen (Camera Control): once unlocked, it waits over the
    /// prompt, to say what it's about (or send as it is).
    @MainActor
    func testAPhotoFromTheLockScreen() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data", "-sample-photo"]
        app.launch()
        XCTAssertTrue(app.descendants(matching: .any)["attached-photos"].waitForExistence(timeout: 10))
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "ready to say what it's about")
        XCTAssertTrue(app.buttons["prompt-send"].exists, "a photo can go without words")
        shot(app, "18-photo-attached")
        let prompt = app.descendants(matching: .any)["prompt"]
        prompt.typeText("Why is this going up?")
        app.buttons["prompt-send"].tap()
        XCTAssertTrue(app.staticTexts["Why is this going up?"].waitForExistence(timeout: 3))
        XCTAssertFalse(app.descendants(matching: .any)["attached-photos"].exists, "sent with it")
        XCTAssertTrue(app.staticTexts.containing(NSPredicate(format: "label BEGINSWITH 'On it'")).firstMatch.waitForExistence(timeout: 5))
        shot(app, "19-photo-sent")
    }

    /// Open a `pico://` link, as the system does (it may ask first).
    @MainActor
    private func open(_ app: XCUIApplication, _ link: String) {
        app.open(URL(string: link)!)
        let open = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["Open"]
        if open.waitForExistence(timeout: 2) { open.tap() }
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
