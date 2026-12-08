// Pico's camera, opened from each place in the app it can be opened from, as the Camera Control
// opens it with Pico in front (its intent asks for the camera, through `IntentInbox`): the
// stories in docs/camera.md. The Simulator has no camera: a stand-in takes a made-up photo.

import XCTest

@MainActor
final class CameraTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private func launch(_ more: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data"] + more
        app.launch()
        XCTAssertTrue(app.buttons["tab-cards"].waitForExistence(timeout: 10))
        return app
    }

    private func any(_ app: XCUIApplication, _ id: String) -> XCUIElement {
        app.descendants(matching: .any)[id]
    }

    private func shot(_ app: XCUIApplication, _ name: String) {
        let attachment = XCTAttachment(screenshot: app.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    /// The Camera Control pressed with Pico in front: its intent asks for the camera, which comes
    /// up over whatever's showing (`TestPresses` in the app).
    private func press() {
        CFNotificationCenterPostNotification(
            CFNotificationCenterGetDarwinNotifyCenter(),
            CFNotificationName("com.picolayer.pico.test.camera" as CFString), nil, nil, true
        )
    }

    private func openCamera(_ app: XCUIApplication) {
        press()
        XCTAssertTrue(any(app, "camera-shutter").waitForExistence(timeout: 5), "the camera comes up")
    }

    private func shoot(_ app: XCUIApplication) {
        any(app, "camera-shutter").tap()
        XCTAssertTrue(any(app, "camera-shutter").waitForNonExistence(timeout: 5), "the camera closes once it's taken")
    }

    /// Home, with `count` photos in the prompt and the keyboard up.
    private func expectReadyForANote(_ app: XCUIApplication, count: Int = 1) {
        XCTAssertTrue(any(app, "prompt-attachment").waitForExistence(timeout: 5), "what it took is in the prompt")
        XCTAssertEqual(app.descendants(matching: .any).matching(identifier: "prompt-attachment").count, count)
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5), "ready to type a note")
        XCTAssertTrue(app.buttons["tab-cards"].isHittable, "on the home screen")
        XCTAssertFalse(app.navigationBars["Settings"].exists, "Settings closed")
    }

    // 1
    func testFromHomeThePhotoWaitsInThePrompt() {
        let app = launch()
        openCamera(app)
        shot(app, "camera-ask")
        shoot(app)
        expectReadyForANote(app)
        shot(app, "photo-in-prompt")
    }

    /// `pico://camera` (a shortcut that opens the link) goes the same way.
    func testTheLinkOpensTheCamera() {
        let app = launch()
        app.open(URL(string: "pico://camera")!)
        XCTAssertTrue(any(app, "camera-shutter").waitForExistence(timeout: 5))
        shoot(app)
        expectReadyForANote(app)
    }

    // 2
    func testWhileTypingWhatITypedStays() {
        let app = launch()
        let prompt = any(app, "prompt")
        prompt.tap()
        prompt.typeText("Is this the right cable?")
        openCamera(app)
        shoot(app)
        expectReadyForANote(app)
        XCTAssertEqual(prompt.value as? String, "Is this the right cable?")
    }

    // 3: pressing the Camera Control in Settings left Settings open, the prompt unfocused.
    func testFromSettingsSettingsCloses() {
        let app = launch()
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5))
        openCamera(app)
        shoot(app)
        XCTAssertTrue(app.navigationBars["Settings"].waitForNonExistence(timeout: 5), "Settings closes")
        expectReadyForANote(app)
    }

    // 4
    func testFromASettingsPageSettingsCloses() {
        let app = launch()
        app.buttons["Settings"].tap()
        any(app, "settings-buttons").tap()
        XCTAssertTrue(app.navigationBars["Buttons and Shortcuts"].waitForExistence(timeout: 5))
        openCamera(app)
        shoot(app)
        XCTAssertTrue(app.navigationBars["Buttons and Shortcuts"].waitForNonExistence(timeout: 5), "all of Settings closes")
        expectReadyForANote(app)
    }

    // 5
    func testFromACardBackHome() {
        let app = launch()
        app.staticTexts["Reply to Sam about the deploy window"].tap()
        XCTAssertTrue(app.buttons["Send"].waitForExistence(timeout: 5))
        openCamera(app)
        shoot(app)
        expectReadyForANote(app)
    }

    // 6
    func testFromATaskTheTaskCloses() {
        let app = launch()
        app.buttons["tab-chat"].tap()
        let task = app.links["t32"].firstMatch
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.tap()
        XCTAssertTrue(app.buttons["Open"].waitForExistence(timeout: 5), "the task's up")
        openCamera(app)
        shoot(app)
        XCTAssertTrue(app.buttons["Open"].waitForNonExistence(timeout: 5), "the task closes")
        expectReadyForANote(app)
    }

    // 7
    func testClosingLeavesYouWhereYouWere() {
        let app = launch()
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5))
        openCamera(app)
        any(app, "camera-close").tap()
        XCTAssertTrue(any(app, "camera-shutter").waitForNonExistence(timeout: 5))
        XCTAssertTrue(app.navigationBars["Settings"].exists, "still in Settings")
        app.buttons["Done"].tap()
        XCTAssertTrue(app.navigationBars["Settings"].waitForNonExistence(timeout: 5))
        XCTAssertFalse(any(app, "prompt-attachment").exists, "nothing attached")
        // And Settings opens again (it really closed, not only from sight).
        app.buttons["Settings"].tap()
        XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5))
    }

    // 8
    func testDescribeSendsAtOnce() {
        let app = launch()
        openCamera(app)
        any(app, "camera-mode-describe").tap()
        XCTAssertEqual(any(app, "camera-hint").label, "Describe what's in this.")
        shot(app, "camera-describe")
        shoot(app)
        XCTAssertTrue(app.staticTexts["Describe what's in this."].waitForExistence(timeout: 5), "it went, with the mode's prompt")
        XCTAssertTrue(app.staticTexts.containing(NSPredicate(format: "label BEGINSWITH 'On it'")).firstMatch.waitForExistence(timeout: 5), "and Pico answers")
        XCTAssertFalse(any(app, "prompt-attachment").exists, "nothing waits in the prompt")
        XCTAssertFalse(app.keyboards.firstMatch.exists, "no keyboard: there's nothing to type")
    }

    // 9
    func testSwipingChangesTheMode() {
        let app = launch()
        openCamera(app)
        let hint = any(app, "camera-hint")
        XCTAssertEqual(hint.label, "Goes to the prompt, for you to add a note")
        any(app, "pico-camera").swipeLeft()
        XCTAssertTrue(any(app, "camera-mode-describe").isSelected)
        XCTAssertEqual(any(app, "camera-hint").label, "Describe what's in this.")
        any(app, "pico-camera").swipeLeft()
        XCTAssertTrue(any(app, "camera-mode-similar").isSelected)
        any(app, "pico-camera").swipeRight()
        any(app, "pico-camera").swipeRight()
        XCTAssertTrue(any(app, "camera-mode-ask").isSelected)
    }

    // 10
    func testPressingAgainShowsOneCamera() {
        let app = launch()
        openCamera(app)
        press()
        XCTAssertEqual(app.descendants(matching: .any).matching(identifier: "camera-shutter").count, 1)
        shoot(app)
        expectReadyForANote(app)
    }

    // 11
    func testStartingFromTheButtonOpensTheCamera() {
        let app = XCUIApplication()
        app.launchArguments = ["-sample-data", "-open-camera"]
        app.launch()
        XCTAssertTrue(any(app, "camera-shutter").waitForExistence(timeout: 10), "Pico starts with its camera up")
        shoot(app)
        expectReadyForANote(app)
    }

    // 12
    func testAModeOfYourOwn() {
        let app = launch()
        app.buttons["Settings"].tap()
        any(app, "settings-camera").tap()
        XCTAssertTrue(app.navigationBars["Pico Camera"].waitForExistence(timeout: 5))
        any(app, "camera-mode-add").tap()
        let name = any(app, "camera-mode-name")
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        name.tap()
        name.typeText("Menu")
        let prompt = any(app, "camera-mode-prompt")
        prompt.tap()
        prompt.typeText("Translate the menu into English")
        app.buttons["fork.knife"].tap()
        any(app, "camera-mode-done").tap()
        any(app, "camera-modes-save").tap()
        XCTAssertTrue(any(app, "camera-mode-row-m3").waitForExistence(timeout: 5))
        shot(app, "camera-modes")
        // From right here, in Settings.
        openCamera(app)
        // Yours is last: swipe to it.
        for _ in 0..<3 { any(app, "pico-camera").swipeLeft() }
        XCTAssertTrue(any(app, "camera-mode-m3").isSelected)
        XCTAssertEqual(any(app, "camera-hint").label, "Translate the menu into English")
        shoot(app)
        XCTAssertTrue(app.staticTexts["Translate the menu into English"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.navigationBars["Pico Camera"].exists, "Settings closed, to see it answered")
    }
}
