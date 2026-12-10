// Visual tests: each screen the iPhone gained from the Mac (docs/features.md), drawn with made-up
// data in light and dark, compared with the pictures kept in `__Snapshots__` (recorded on one
// simulator, named in `__Snapshots__/DEVICE`; elsewhere they're drawn but not compared). A
// picture that differs fails the test, and what it drew lands in `__Snapshots__/Failures/`.
// Record them again with `TEST_RUNNER_PICO_RECORD_SNAPSHOTS=1` (xcodebuild passes it on).

import SwiftUI
import Testing
import UIKit
@testable import Pico

@MainActor
@Suite(.serialized)
struct SnapshotTests {
    @Test(arguments: [false, true])
    func cards(dark: Bool) async throws {
        try await Snapshot.check("cards", dark: dark) { NavigationStack { CardsView() } }
    }

    @Test func cardsByProject() async throws {
        try await Snapshot.check("cards-by-project", dark: false, groupBy: .project) { NavigationStack { CardsView() } }
    }

    @Test func cardsByPriority() async throws {
        try await Snapshot.check("cards-by-priority", dark: false, groupBy: .priority) { NavigationStack { CardsView() } }
    }

    @Test(arguments: [false, true])
    func aReplyToSendOrReactTo(dark: Bool) async throws {
        try await Snapshot.check("card-reply", dark: dark) { NavigationStack { CardDetailView(id: 5) } }
    }

    @Test(arguments: [false, true])
    func quarantine(dark: Bool) async throws {
        try await Snapshot.check("card-quarantine", dark: dark) { NavigationStack { CardDetailView(id: 6) } }
    }

    @Test func aCardWithChecksStepsAndLinks() async throws {
        try await Snapshot.check("card-steps", dark: false, height: 1100) { NavigationStack { CardDetailView(id: 4) } }
    }

    @Test(arguments: [false, true])
    func aPermissionRequest(dark: Bool) async throws {
        try await Snapshot.check("decision-permission", dark: dark) { NavigationStack { DecisionDetailView(id: 13) } }
    }

    @Test(arguments: [false, true])
    func aLongQuestion(dark: Bool) async throws {
        try await Snapshot.check("decision-long-question", dark: dark) { NavigationStack { DecisionDetailView(id: 14) } }
    }

    @Test func severalStepsAtOnce() async throws {
        try await Snapshot.check("card-steps-together", dark: false, height: 1000) { NavigationStack { CardDetailView(id: 3) } }
    }

    @Test(arguments: [false, true])
    func aTaskAndItsThread(dark: Bool) async throws {
        try await Snapshot.check("task-peek", dark: dark, height: 520) { TaskPeek(id: 32) { _ in } }
    }

    @Test func aTaskInFullWithItsThread() async throws {
        try await Snapshot.check("task-thread", dark: false) { NavigationStack { TaskDetailView(id: 32) } }
    }

    @Test func aDecisionFromHistory() async throws {
        try await Snapshot.check("history-decision", dark: false, height: 1000) { NavigationStack { HistoryDetailView(key: "d9") } }
    }

    @Test func aCardFromHistory() async throws {
        try await Snapshot.check("history-card", dark: false) { NavigationStack { HistoryDetailView(key: "c1") } }
    }

    /// Now and Threads: every thread, the filters and search over them.
    @Test(arguments: [false, true])
    func threads(dark: Bool) async throws {
        try await Snapshot.check("threads", dark: dark) { NavigationStack { ThreadsView(filter: .constant(.all)) } }
    }

    /// A thread, whole: Sam in Slack, the decision you made, a note, then the card up now.
    @Test(arguments: [false, true])
    func aThread(dark: Bool) async throws {
        try await Snapshot.check("thread", dark: dark, height: 1000) { NavigationStack { ThreadPage(key: "s1") } }
    }

    /// What you asked, Pico's answer, the card, the work and the decision up now.
    @Test func aThreadYouStarted() async throws {
        try await Snapshot.check("thread-asked", dark: false, height: 1000) { NavigationStack { ThreadPage(key: "m1") } }
    }

    /// Now: the inbox, with the work going on over it.
    @Test func now() async throws {
        try await Snapshot.check("now", dark: true, height: 500) { NavigationStack { NowView {} } }
    }

    @Test(arguments: [false, true])
    func settings(dark: Bool) async throws {
        try await Snapshot.check("settings", dark: dark, height: 1300) { SettingsView() }
    }

    @Test func usage() async throws {
        try await Snapshot.check("settings-usage", dark: false, height: 2250) { NavigationStack { UsageView() } }
    }

    @Test func appearance() async throws {
        try await Snapshot.check("settings-appearance", dark: false, height: 1500) { NavigationStack { AppearanceView() } }
    }

    /// Pico's camera (here a stand-in for what it sees): Pico at the top between close and the
    /// flash, the scanner's corners and the shutter in the accent, and the modes under it, the one
    /// it's on saying what it does.
    @Test func theCameraIsPicos() async throws {
        let engine = CameraEngine(standIn: true)
        await engine.start(modes: [], mode: 0, askFirst: false)
        try await Snapshot.check("camera", dark: true, height: 874) {
            CaptureView(modes: CameraMode.defaults, took: { _, _ in }, close: {}, engine: engine)
        }
    }

    /// Settings → Pico Camera: the modes, what each does, and adding one.
    @Test func cameraModes() async throws {
        try await Snapshot.check("settings-camera", dark: false) { NavigationStack { CameraModesView() } }
    }

    /// How to put Pico on the Action button and the Camera Control, and its shortcuts.
    @Test func buttons() async throws {
        try await Snapshot.check("settings-buttons", dark: false, height: 1700) { NavigationStack { ButtonsView() } }
    }

    /// Nothing needs you: Pico, content; pleased when work has just finished.
    @Test(arguments: [false, true])
    func allClear(dark: Bool) async throws {
        try await Snapshot.check("all-clear", dark: dark, height: 240) {
            HStack(spacing: 40) { AllClear(done: false); AllClear(done: true) }.frame(maxWidth: .infinity, maxHeight: .infinity).background(Color.canvas)
        }
    }

    /// Pico in the Dynamic Island: the compact view in each state, and the Lock Screen's.
    @Test func island() async throws {
        try await Snapshot.check("island", dark: true, height: 580) {
            VStack(spacing: 14) {
                ForEach([PicoPose.working, .needs, .blocked, .done, .asleep], id: \.self) { pose in
                    let state = PicoActivityAttributes.ContentState(pose: pose, label: "", count: pose == .needs ? 2 : pose == .blocked ? 1 : pose == .done ? 4 : 3, spin: 90, colour: 0x00F0C8)
                    HStack {
                        PicoView(pose: pose, colour: state.colour, spin: state.spin).frame(width: 24, height: 24)
                        Spacer()
                        IslandCount(state: state)
                    }
                    .padding(.horizontal, 10)
                    .frame(width: 224, height: 37)
                    .background(.black, in: .capsule)
                }
                ForEach([IslandState(pose: .working, label: "running", count: 3), .offline], id: \.pose) { island in
                    IslandSummary(state: .init(pose: island.pose, label: island.label, count: island.count, spin: 0, colour: 0x00F0C8))
                        .padding(16)
                        .background(.black.opacity(0.85), in: .rect(cornerRadius: 22))
                        .padding(.horizontal, 16)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(hex: 0x1C2E2A))
        }
    }

    @Test func slack() async throws {
        try await Snapshot.check("settings-slack", dark: false, height: 1200) { NavigationStack { SlackView() } }
    }

    @Test func contextsAndLearned() async throws {
        try await Snapshot.check("settings-contexts", dark: false) { NavigationStack { ContextsView() } }
        try await Snapshot.check("settings-learned", dark: false) { NavigationStack { LearnedView() } }
        try await Snapshot.check("settings-agents", dark: false, height: 1500) { NavigationStack { AgentsView() } }
        try await Snapshot.check("settings-projects", dark: false, height: 1500) { NavigationStack { ProjectsView() } }
    }

    @Test(arguments: [false, true])
    func thePrompt(dark: Bool) async throws {
        try await Snapshot.check("prompt", dark: dark, height: 320) { PromptPieces() }
    }

    /// A reply on its way (with Undo), and one that didn't go out (why, over what you wrote).
    @Test(arguments: [false, true])
    func sendingAndUnsent(dark: Bool) async throws {
        try await Snapshot.check("sending", dark: dark) { SendingPieces() }
    }

    @Test func theComparisonSeesAChange() async throws {
        let size = CGSize(width: 200, height: 80)
        let a = try await Snapshot.draw(Text("Done").padding(), size: size, dark: false)
        let same = try await Snapshot.draw(Text("Done").padding(), size: size, dark: false)
        let b = try await Snapshot.draw(Text("Later").padding(), size: size, dark: false)
        #expect(Snapshot.differs(a, same) == 0)
        #expect(Snapshot.differs(a, b) > 0.002)
    }

    @Test func printedTables() async throws {
        let text = """
            Orders by status
             status    | orders |  share
            -----------+--------+--------
             paid      |  4,120 |  91.2%
             refunded  |    310 |   6.9%
             disputed  |     86 |   1.9%
            (3 rows)

            +----+---------+
            | id | queue   |
            +----+---------+
            |  1 | emails  |
            |  2 | exports |
            +----+---------+
            """
        try await Snapshot.check("markdown-printed", dark: false, height: 420) {
            ScrollView { MarkdownView(text).padding(20) }.background(.canvas)
        }
    }

    @Test func markdown() async throws {
        let text = """
            ## Deploy
            The cart service timed out after https://github.com/example/storefront/pull/518 (see t32).

            | Service | p95 | Errors |
            |---|--:|--:|
            | cart | 2.4 s | 2.3% |
            | search | 180 ms | 0.1% |

            ---
            - Roll back
              - or scale out
            """
        try await Snapshot.check("markdown", dark: false, height: 520) {
            ScrollView { MarkdownView(text).padding(20) }.background(.canvas)
        }
    }
}

/// The prompt's pieces, together, as the home screen stacks them (with a fixed placeholder: the
/// real one changes with the time of day).
private struct PromptPieces: View {
    @Environment(AppModel.self) private var model
    @State private var text = "ask @sa"
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: 10) {
            Spacer()
            ReplyPill(title: "Bumped serde to 1.0.229") {}
            LinksStrip(text: "see https://github.com/example/storefront/pull/518 and https://docs.rs/serde/1.0.229 then")
            AttachmentsStrip()
            Composer(text: $text, placeholder: "What should happen next?", focus: $focused, leading: { AddMenu() }, trailing: { AccessMenu() }) {}
                .suggestions(for: $text)
        }
        .padding(12)
        .background(.canvas)
        .task {
            model.attach(Data(count: 2048), name: "deploy-log.txt", type: "text/plain")
        }
    }
}

private struct SendingPieces: View {
    @Environment(AppModel.self) private var model
    @State private var ready = false

    var body: some View {
        VStack(spacing: 10) {
            if let going = Self.going(model) {
                GoingRow(item: .reply(going)) {}
                    .padding(.horizontal, 12)
            }
            if ready { NavigationStack { CardDetailView(id: 5) } }
        }
        .padding(.top, 12)
        .background(.canvas)
        .task {
            // Card 5's reply didn't go out: why, over what you wrote.
            if let i = model.brief?.cards.firstIndex(where: { $0.id == 5 }) {
                model.brief?.cards[i].reply?.failed = "Slack said no: channel_not_found"
                model.brief?.cards[i].reply?.edited = "Yes, Friday 4pm works. Posting here when it starts."
            }
            ready = true
        }
    }

    /// Card 5's reply on its way, due already: the picture never depends on the clock.
    static func going(_ model: AppModel) -> Card? {
        guard var card = model.brief?.cards.first(where: { $0.id == 5 }) else { return nil }
        card.reply?.sendsAt = .distantPast
        card.reply?.failed = nil
        return card
    }
}

@MainActor
enum Snapshot {
    /// The device the pictures were recorded on; elsewhere, they're drawn but not compared.
    static var device: String {
        "\(UIDevice.current.systemName) \(UIDevice.current.systemVersion), \(Int(UIScreen.main.bounds.width))x\(Int(UIScreen.main.bounds.height))"
    }

    static let folder = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appending(path: "__Snapshots__")

    static var recording: Bool { ProcessInfo.processInfo.environment["PICO_RECORD_SNAPSHOTS"] == "1" }

    /// Draw `view` (with made-up data) and compare it with its picture.
    static func check(
        _ name: String,
        dark: Bool,
        width: CGFloat = 393,
        height: CGFloat = 852,
        groupBy: GroupBy = .none,
        @ViewBuilder _ view: () -> some View
    ) async throws {
        let file = "\(name)\(dark ? "-dark" : "").png"
        // What's kept on this simulator (a UI test's choices, yours) doesn't change the picture.
        InboxSettings.shared.reset()
        InboxSettings.shared.display.groupBy = groupBy
        let look = Appearance.shared
        (look.theme, look.accent, look.icon, look.island) = (.system, .teal, IconChoice(style: .soft3d, colour: nil), true)
        look.usageShows = .used
        look.layout = .tabs
        let model = AppModel.preview()
        let image = try await draw(view().environment(model).tint(.ink), size: CGSize(width: width, height: height), dark: dark)
        let png = try #require(image.pngData())
        let reference = folder.appending(path: file)
        let fm = FileManager.default
        if recording {
            try fm.createDirectory(at: folder, withIntermediateDirectories: true)
            try png.write(to: reference)
            try device.write(to: folder.appending(path: "DEVICE"), atomically: true, encoding: .utf8)
            return
        }
        let recordedOn = try? String(contentsOf: folder.appending(path: "DEVICE"), encoding: .utf8)
        guard recordedOn == device else { return } // drawn (it didn't crash), not compared
        guard let kept = try? Data(contentsOf: reference), let keptImage = UIImage(data: kept) else {
            Issue.record("No picture for \(file): record them (TEST_RUNNER_PICO_RECORD_SNAPSHOTS=1)")
            return
        }
        let difference = differs(image, keptImage)
        if difference > 0.002 {
            let failures = folder.appending(path: "Failures")
            try? fm.createDirectory(at: failures, withIntermediateDirectories: true)
            try? png.write(to: failures.appending(path: file))
            Issue.record("\(file) looks different: \(String(format: "%.2f", difference * 100))% of it changed (see __Snapshots__/Failures/\(file))")
        }
    }

    /// `view` drawn in a window of its own, at `size`, a pixel a point (enough to see a change,
    /// and light to keep).
    static func draw(_ view: some View, size: CGSize, dark: Bool) async throws -> UIImage {
        let scene = try #require(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        window.frame = CGRect(origin: .zero, size: size)
        window.overrideUserInterfaceStyle = dark ? .dark : .light
        window.windowLevel = .alert + 1
        let host = UIHostingController(rootView: view)
        window.rootViewController = host
        window.isHidden = false
        defer { window.isHidden = true }
        // Its tasks run (what it loads, made up) and it settles.
        for _ in 0..<6 {
            try await Task.sleep(for: .milliseconds(100))
            window.layoutIfNeeded()
        }
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.opaque = true
        return UIGraphicsImageRenderer(size: size, format: format).image { _ in
            window.drawHierarchy(in: CGRect(origin: .zero, size: size), afterScreenUpdates: true)
        }
    }

    /// How much of `a` differs from `b` (0 to 1): pixels any channel of which is off by more
    /// than a little (antialiasing), or everything when their sizes differ.
    static func differs(_ a: UIImage, _ b: UIImage) -> Double {
        guard let pa = pixels(a), let pb = pixels(b), pa.width == pb.width, pa.height == pb.height else { return 1 }
        var off = 0
        for i in stride(from: 0, to: pa.bytes.count, by: 4) {
            for c in 0..<3 where abs(Int(pa.bytes[i + c]) - Int(pb.bytes[i + c])) > 12 {
                off += 1
                break
            }
        }
        return Double(off) / Double(pa.width * pa.height)
    }

    private static func pixels(_ image: UIImage) -> (bytes: [UInt8], width: Int, height: Int)? {
        guard let cg = image.cgImage else { return nil }
        let (w, h) = (cg.width, cg.height)
        var bytes = [UInt8](repeating: 0, count: w * h * 4)
        let drawn = bytes.withUnsafeMutableBytes { buffer -> Bool in
            guard let ctx = CGContext(data: buffer.baseAddress, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                      space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            else { return false }
            ctx.draw(cg, in: CGRect(x: 0, y: 0, width: w, height: h))
            return true
        }
        return drawn ? (bytes, w, h) : nil
    }
}
