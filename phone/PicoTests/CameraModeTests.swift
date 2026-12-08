// Pico's camera's modes, and what the app does with what the camera took: the stories in
// docs/camera.md the UI tests can't reach (the lock screen's camera, and the Mac's word on the
// modes).

import Foundation
import Testing
@testable import Pico

@MainActor
struct CameraModeTests {
    /// What the Mac sends for Pico's own (`crates/core/src/camera.rs`, its test
    /// `the_defaults_are_the_iphones`) is what the iPhone starts with.
    @Test func picosOwnModesAreTheMacs() throws {
        let fromTheMac = #"[{"id":"ask","name":"Ask","symbol":"text.bubble","prompt":""},{"id":"describe","name":"Describe","symbol":"text.viewfinder","prompt":"Describe what's in this."},{"id":"similar","name":"Find similar","symbol":"magnifyingglass","prompt":"Find things like what's in this online: what it is, where to buy it, and roughly what it costs."}]"#
        let modes = try JSONDecoder().decode([CameraMode].self, from: Data(fromTheMac.utf8))
        #expect(modes == CameraMode.defaults)
        #expect(modes.first == .ask && !CameraMode.ask.sends)
        #expect(modes.dropFirst().allSatisfy { $0.sends })
    }

    @Test func aModeWithoutAPromptOrIdDecodes() throws {
        let mode = try JSONDecoder().decode(CameraMode.self, from: Data(#"{"name":"Plant","symbol":"leaf"}"#.utf8))
        #expect(mode == CameraMode(id: "", name: "Plant", symbol: "leaf"))
        #expect(!mode.sends)
        #expect(mode.hint == "Goes to the prompt, for you to add a note")
    }

    /// Story 17: Apple keeps what the app tells the lock screen's camera under 4 KB; the most
    /// modes, with the longest of everything, fit.
    @Test func theLockScreenIsToldTheModesInUnder4KB() throws {
        let longest = (0 ..< CameraMode.max).map { i in
            CameraMode(
                id: "m\(i)",
                name: String(repeating: "N", count: CameraMode.longestName),
                symbol: "rectangle.and.hand.point.up.left.filled",
                prompt: String(repeating: "p", count: CameraMode.longestPrompt)
            ).forLockScreen
        }
        let context = PicoCaptureContext(colour: 0x2FD4BF, modes: longest)
        let size = try JSONEncoder().encode(context).count
        #expect(size < 4096, "\(size) bytes")
        #expect(longest[0].prompt.count == 80)
    }

    @Test func theModesAreKeptForWhenTheMacsAway() {
        let defaults = UserDefaults(suiteName: "pico-tests-\(UUID())")!
        #expect(CameraModes.saved(in: defaults) == CameraMode.defaults)
        let mine = CameraMode.defaults + [CameraMode(id: "m3", name: "Menu", symbol: "fork.knife", prompt: "Translate it")]
        CameraModes.keep(mine, in: defaults)
        #expect(CameraModes.saved(in: defaults) == mine)
    }

    /// The lock screen's camera keeps the mode beside what it took.
    @Test func theModeIsKeptBesideWhatWasTaken() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: "captures-test-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let photo = try Captured.photo(Data([0xFF, 0xD8, 0xFF])).keep(in: folder, mode: "describe")
        let plain = try Captured.photo(Data([0xFF, 0xD8, 0xFF])).keep(in: folder, at: .now.addingTimeInterval(1))
        #expect(Captured.mode(of: photo) == "describe")
        #expect(Captured.mode(of: plain) == nil)
        #expect(Captured.files(in: folder) == [photo, plain], "the mode isn't a file to send")
    }

    /// Story 13: taken in Ask on the lock screen, it waits in the prompt, ready for a note.
    @Test func lockScreenAskWaitsInThePrompt() async throws {
        let model = AppModel.preview()
        let folder = try session(["ask"])
        defer { try? FileManager.default.removeItem(at: folder) }
        let asked = model.wantsPrompt
        var done: [URL] = []
        await model.send(captures: [folder]) { done.append($0) }
        #expect(model.attachments.count == 1)
        #expect(model.attachments.first?.uploaded != nil)
        #expect(model.wantsPrompt == asked + 1, "the prompt, focused")
        #expect(done == [folder], "the folder goes once it's at the Mac")
    }

    /// Story 14: taken in a mode that sends, it goes with the mode's prompt.
    @Test func lockScreenModeSendsItsPrompt() async throws {
        let model = AppModel.preview()
        let folder = try session(["describe", nil])
        defer { try? FileManager.default.removeItem(at: folder) }
        let home = model.wantsHome
        await model.send(captures: [folder]) { _ in }
        #expect(model.requests.contains { $0.text == "Describe what's in this." && $0.files.count == 1 })
        #expect(model.attachments.count == 1, "the one without a mode waits in the prompt")
        #expect(model.wantsHome == home, "the prompt's asked for instead")
    }

    /// Story 15: what didn't reach the Mac stays, for next time.
    @Test func whatDidntReachTheMacWaits() async throws {
        let model = AppModel(link: .sample)
        let folder = try session(["describe"])
        defer { try? FileManager.default.removeItem(at: folder) }
        var done: [URL] = []
        await model.send(captures: [folder]) { done.append($0) }
        #expect(done.isEmpty)
    }

    /// The app's camera: Ask attaches it, ready for a note; a mode that sends sends it, and the
    /// home screen comes up to show it.
    @Test func theAppsCameraAttachesOrSends() async throws {
        let model = AppModel.preview()
        let asked = model.wantsPrompt
        model.took(.photo(Data([0xFF, 0xD8, 0xFF])), mode: .ask)
        #expect(model.wantsPrompt == asked + 1)
        try await Task.sleep(for: .milliseconds(200))
        #expect(model.attachments.count == 1)

        let home = model.wantsHome
        model.took(.photo(Data([0xFF, 0xD8, 0xFF])), mode: CameraMode.defaults[1])
        #expect(model.wantsHome == home + 1)
        try await Task.sleep(for: .milliseconds(200))
        #expect(model.requests.last?.text == "Describe what's in this.")
        #expect(model.attachments.count == 1, "what was in the prompt stays there")
    }

    /// A session's folder as the lock screen's camera leaves it: a photo for each mode (nil: none
    /// said).
    private func session(_ modes: [String?]) throws -> URL {
        let folder = FileManager.default.temporaryDirectory.appending(path: "session-\(UUID().uuidString)")
        for (i, mode) in modes.enumerated() {
            try Captured.photo(Data([0xFF, 0xD8, 0xFF])).keep(in: folder, at: Date(timeIntervalSince1970: 1_800_000_000 + Double(i)), mode: mode)
        }
        return folder
    }
}
