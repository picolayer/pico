// The app's state: the link to the Mac, what's in front of you (the brief), the conversation
// with Pico, and everything you can do about them. Follows the Mac's live stream while the app
// is open, and reconnects on its own.

import Foundation
import Observation
import UIKit
import UserNotifications

/// Something you asked from the phone: on its way, being worked on, answered, or not sent. It
/// shows over the prompt until it settles (then it's in Chat), like the Mac's requests under its
/// prompt.
struct Request: Identifiable, Equatable {
    enum State: Equatable {
        case sending
        case sent(signal: Int)
        case answered(LeadMessage)
        case failed(String)
    }

    let id = UUID()
    /// What it says over the prompt and in Chat (what you typed).
    var text: String
    var state: State
    var at = Date()
    /// What went to Pico when it differs from what you typed (a reply to a card says which).
    var sent: String?
    /// The card or decision it replies to, by its title.
    var about: String?
    /// The names of the files attached to it.
    var files: [String] = []

    /// Not answered yet (or not sent): Chat shows it in its place until the reply comes.
    var pending: Bool {
        if case .answered = state { false } else { true }
    }

    /// Pico's id for it, once it has one.
    var signal: Int? {
        switch state {
        case .sent(let signal): signal
        case .answered(let message): message.signalId
        case .sending, .failed: nil
        }
    }
}

/// When "later" can be, like the Mac's menu (and Slack's reminders).
struct LaterTime: Identifiable {
    var label: String
    var at: Date
    var id: String { label }

    static func choices(from now: Date = .now, calendar: Calendar = .current) -> [LaterTime] {
        func at9(days: Int) -> Date {
            let day = calendar.date(byAdding: .day, value: days, to: now) ?? now
            return calendar.date(bySettingHour: 9, minute: 0, second: 0, of: day) ?? day
        }
        // Next Monday: a week on when it's Monday today (weekday 2 is Monday).
        let weekday = calendar.component(.weekday, from: now)
        let toMonday = (9 - weekday) % 7 == 0 ? 7 : (9 - weekday) % 7
        return [
            LaterTime(label: String(localized: "In 1 hour"), at: now.addingTimeInterval(3600)),
            LaterTime(label: String(localized: "In 3 hours"), at: now.addingTimeInterval(3 * 3600)),
            LaterTime(label: String(localized: "Tomorrow at 9:00"), at: at9(days: 1)),
            LaterTime(label: String(localized: "Monday at 9:00"), at: at9(days: toMonday)),
        ]
    }
}

@MainActor
@Observable
final class AppModel {
    enum Connection: Equatable {
        /// Not linked, or not started yet.
        case idle
        case connecting
        case live
        /// Can't reach the Mac; says why.
        case offline(String)
    }

    private(set) var link: MacLink?
    private(set) var connection: Connection = .idle {
        didSet { if connection != oldValue { showIsland() } }
    }
    /// What's in front of you; nil until the Mac first answers.
    var brief: Brief? {
        didSet { showIsland() }
    }
    /// What Pico said, oldest first.
    private(set) var messages: [LeadMessage] = []
    /// What Pico is doing right now.
    private(set) var activity: LeadActivity?
    /// What you asked from here, until it settles.
    private(set) var requests: [Request] = []
    private(set) var history: [HistoryItem]?
    /// Every thread, newest activity first (the Now and Threads layout); nil until asked.
    var threads: [ThreadSummary]?
    /// Why the link ended on the Mac's side, to say so on the link screen.
    private(set) var unlinkedReason: String?
    /// Something that went wrong, to show once.
    var problem: String?
    /// What failed last, and how to do it again (the alert's Try Again).
    private var failure: (problem: String, again: @MainActor () async -> Void)?
    /// Goes up each time something you did worked (for a haptic).
    var successes = 0
    /// Goes up when something asks for the prompt (`pico://ask`, what the camera took waiting in
    /// it): the home screen closes what's over it and focuses it.
    private(set) var wantsPrompt = 0
    /// Goes up when what you asked from elsewhere (the camera) should be in sight: the home screen
    /// closes what's over it.
    private(set) var wantsHome = 0
    /// The modes of Pico's camera, as the Mac last said (`CameraMode`).
    private(set) var cameraModes = CameraModes.saved()
    /// A card or decision a notification was tapped for: the home screen opens it.
    var opening: Route?
    /// A card that answers what you just asked: the home screen opens it, unless you're in the
    /// middle of something.
    var answering: Route?
    /// Cards that have been up (since the app started): one answering you opens only once.
    private var cardsSeen: Set<Int> = []
    /// The Slack workspace's id, once asked: Slack links open in the Slack app with it.
    var slackTeam: String?
    /// Whether notifications are allowed (nil until asked).
    private(set) var notifications: UNAuthorizationStatus?
    /// This iPhone's address at Apple's push service, and the last one the Mac took.
    private var pushToken: String?
    private var pushTokenSent: String?
    /// Sending what the camera took on the lock screen, now.
    private var sendingCaptures = false
    /// Apple's addresses for the island (`Island.follow`), and what the Mac last took.
    private var islandStart: String?
    private var islandActivity: (id: String, token: String)?
    private var islandSent: IslandRegistration?

    // What the Mac keeps besides the brief (see `Actions.swift`), each nil until it answers.
    /// Developer mode and how much work may do without asking (the shield by the prompt).
    var settings: PicoSettings? {
        // Each project's colour and icon, for every chip.
        didSet { if settings?.projectLooks != oldValue?.projectLooks { ProjectLooks.shared.all = settings?.projectLooks ?? [] } }
    }
    /// What you said about cards (developer mode), newest first.
    var feedback: [CardFeedback] = []
    /// Each agent account's usage (the gauge by the gear, Settings → Usage).
    var usage: AgentsUsage?
    /// Where the tokens and the time went (Settings → Usage → Where it went).
    var spend: SpendReport?
    /// Your time: reading cards and writing to Pico (`Attention.swift`).
    @ObservationIgnored private(set) lazy var attention = AttentionClock { [weak self] in self?.tell($0) }
    /// The card whose detail is open, and whether the app is in front: reading.
    @ObservationIgnored private var lookingAt: AttentionTarget?
    @ObservationIgnored private var inFront = true
    /// The version of Pico on the Mac.
    var macVersion: String?
    /// Sources treated as adversarial (Settings → Connectors).
    var adversaries: [Adversary]?
    /// The worktrees Pico made for work, as they are on disk (Settings → Projects); nil until
    /// asked, or from an older Mac.
    var worktrees: [WorktreeInfo]?
    /// Pages' titles and icons, by link, once looked up (nil inside: none to show).
    var previews: [String: LinkPreview?] = [:]
    /// Files attached to the next message, on their way to the Mac or there.
    var attachments: [PendingAttachment] = []
    /// What the prompt replies to (Ask or reply… on a card's menu): what you type next goes to it.
    var replyingTo: Route?
    /// Your changes to cards' drafted replies, by card, until they're sent or the card goes.
    var replyEdits: [Int: String] = [:]
    /// Cards and decisions you've opened (`c5`, `d12`): the others are marked new.
    private(set) var opened: Set<String> = Set(UserDefaults.standard.stringArray(forKey: "cards.opened") ?? [])
    private var openedKnown = UserDefaults.standard.object(forKey: "cards.opened") != nil

    private(set) var daemon: Daemon?
    private var following: Task<Void, Never>?
    /// Made-up data (previews, UI tests): never reaches for a Mac.
    private(set) var sample = false

    init(link: MacLink? = LinkStore.load()) {
        self.link = link
        // What the Mac showed last, until it answers: the app never starts blank.
        if link != nil { brief = BriefCache.load() }
    }

    var isLinked: Bool { link != nil }

    /// Open ready to type.
    func askForPrompt() {
        wantsPrompt += 1
    }

    /// Back to the home screen, to see what you asked.
    func goHome() {
        wantsHome += 1
    }

    /// Whether you've opened it (`c5`, `d12`), here or on another device.
    func isNew(_ key: String) -> Bool { !opened.contains(key) && brief?.opened.contains(key) != true }

    /// The card last opened, when it was new as it opened: while it's open it's ordered as unread
    /// (it moves, with unread first, once it closes), as on the Mac.
    private(set) var fresh: String?

    /// You closed it: it takes its place as read.
    func closed(_ key: String) {
        if fresh == key { fresh = nil }
    }

    /// You opened it: it's not new any more, here or on your other devices.
    func markOpened(_ key: String) {
        fresh = isNew(key) ? key : nil
        guard !opened.contains(key) else { return }
        opened.insert(key)
        saveOpened()
        guard !sample, brief?.opened.contains(key) != true else { return }
        // Nothing said if it doesn't go: it's still opened here.
        Task { try? await daemon?.post("v1/opened/\(key)") }
    }

    /// The first time: what's up already counts as opened. Then only what's still up is kept.
    private func noteOpened(in brief: Brief) {
        let keys = Set(brief.cards.map { "c\($0.id)" } + brief.needsYou.map { "d\($0.decisionId)" })
        if !openedKnown {
            openedKnown = true
            opened = keys
        } else {
            opened.formIntersection(keys)
        }
        saveOpened()
    }

    private func saveOpened() {
        guard !sample else { return }
        UserDefaults.standard.set(Array(opened), forKey: "cards.opened")
    }

    /// What needs you, for the tab's badge: open decisions and cards, not good news (work finished).
    var waitingCount: Int { (brief?.needsYou.count ?? 0) + (brief?.cards.filter { $0.tone != .done }.count ?? 0) }

    /// The inbox's groups, as its filters and display options say. `keep` stays though the
    /// filters would hide it (the card open now: opening it made it read); so does the card open
    /// now that was new, in its place.
    func groups(keeping keep: Route? = nil) -> [CardGroup] {
        guard let brief else { return [] }
        let fresh = fresh
        return InboxSettings.shared.arrange(brief, isNew: { self.isNew($0) || $0 == fresh }, keep: keep?.key ?? fresh)
    }

    /// Who's in a card or decision: who sent it, who else is in its conversation, whom it names.
    func people(in item: InboxItem) -> [String] {
        guard let brief else { return [] }
        let all: [InboxItem] = brief.needsYou.map(InboxItem.decision) + brief.cards.map(InboxItem.card)
        return item.people(known: InboxItem.aliases(all))
    }

    /// The decisions and cards in the order the inbox shows them.
    func order(keeping keep: Route? = nil) -> [Route] {
        groups(keeping: keep).flatMap { $0.items.map(\.route) }
    }

    /// What to show after acting on `route` (ask before acting: acting takes it off the list): the
    /// card after it, or the one before when it was the last; nil when it was the only one.
    func next(after route: Route) -> Route? {
        let order = order(keeping: route)
        guard let i = order.firstIndex(of: route) else { return nil }
        if i + 1 < order.count { return order[i + 1] }
        return i > 0 ? order[i - 1] : nil
    }

    // MARK: Linking

    func linked(_ link: MacLink) {
        LinkStore.save(link)
        self.link = link
        unlinkedReason = nil
        successes += 1
        start()
    }

    /// Unlink this phone: on the Mac too, when it can be reached.
    func unlink() async {
        if let daemon, let link {
            try? await daemon.post("v1/devices/\(link.deviceId)/unlink")
        }
        forget(reason: nil)
    }

    private func forget(reason: String?) {
        stop()
        LinkStore.clear()
        BriefCache.clear()
        link = nil
        daemon = nil
        brief = nil
        messages = []
        requests = []
        history = nil
        threads = nil
        activity = nil
        connection = .idle
        islandSent = nil
        unlinkedReason = reason
    }

    // MARK: Following the Mac

    /// Follow the Mac's live stream (when the app comes to the front).
    func start() {
        guard link != nil, following == nil, !sample else { return }
        following = Task { [weak self] in
            await self?.follow()
        }
        Task { await setUpNotifications() }
        Task { await sendCaptures() }
    }

    // MARK: Notifications

    /// Linked: ask for notifications once, then get this iPhone's address for them (every
    /// launch, as Apple asks: it can change).
    func setUpNotifications(asking: Bool = true) async {
        guard link != nil, !sample else { return }
        let center = UNUserNotificationCenter.current()
        var status = await center.notificationSettings().authorizationStatus
        if status == .notDetermined, asking {
            _ = try? await center.requestAuthorization(options: [.alert, .sound])
            status = await center.notificationSettings().authorizationStatus
        }
        notifications = status
        switch status {
        case .authorized, .provisional, .ephemeral:
            UIApplication.shared.registerForRemoteNotifications()
        case .denied:
            // Turned off in Settings: the Mac stops sending.
            if pushTokenSent != nil || pushToken != nil {
                pushToken = nil
                await sendPushToken()
            }
        default:
            break
        }
    }

    /// Apple gave this iPhone its address for notifications: the Mac sends them there.
    func gotPushToken(_ token: Data) async {
        pushToken = token.map { String(format: "%02x", $0) }.joined()
        await sendPushToken()
    }

    private func sendPushToken() async {
        guard let link, pushToken != pushTokenSent else { return }
        struct Registration: Encodable {
            var token: String?
            var env: String
            /// Which app: Pico, or Pico Dev (a developer build).
            var topic = Bundle.main.bundleIdentifier
        }
        guard let daemon = await reach() else { return } // sent once the Mac answers (`apply`)
        do {
            try await daemon.post("v1/devices/\(link.deviceId)/push", Registration(token: pushToken, env: Notes.service))
            pushTokenSent = pushToken
        } catch {
            // Tried again when the Mac next answers.
        }
    }

    /// The Mac, now: the live connection's, or one reached just for this (the app woken in the
    /// background by a notification's button).
    private func reach() async -> Daemon? {
        if let daemon { return daemon }
        guard let link, let base = await Daemon.reachable(link.bases) else { return nil }
        return Daemon(base: base, token: link.token)
    }

    /// A button on a notification, pressed on the lock screen: done without opening the app.
    /// Says so in a notification when it can't be.
    func act(_ action: NoteAction, on item: NoteItem, text: String? = nil) async {
        struct Later: Encodable { var until: Date }
        struct Dismiss: Encodable { var why: String? }
        struct Ask: Encodable { var question: String }
        struct Say: Encodable { var text: String }
        struct Answer: Encodable { var answer: String }
        guard let mac = link?.mac else { return }
        guard let daemon = await reach() else {
            await Notes.failed(String(localized: "Can't reach \(mac). Tailscale has to be on, on both."))
            return
        }
        let typed = text?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        do {
            switch (action, item) {
            case (.done, .card(let id)):
                try await daemon.post("v1/cards/\(id)/dismiss", Dismiss(why: nil))
            case (.inAnHour, _), (.tomorrow, _):
                let choices = LaterTime.choices()
                let until = action == .inAnHour ? choices[0].at : choices[2].at
                let path = switch item {
                case .card(let id): "v1/cards/\(id)/later"
                case .decision(let id): "v1/decisions/\(id)/later"
                }
                try await daemon.post(path, Later(until: until))
            case (.takeSuggestion, .decision(let id)) where !typed.isEmpty:
                // The suggested option, as the notification said it: answered as a tap would.
                try await daemon.post("v1/decisions/\(id)/answer", Answer(answer: typed))
            case (.ask, .decision(let id)) where !typed.isEmpty:
                try await daemon.post("v1/decisions/\(id)/ask", Ask(question: typed))
            case (.tell, .card(let id)) where !typed.isEmpty:
                // As a reply on the Mac says it: which card, and its title when it's known.
                let title = (brief ?? BriefCache.load())?.cards.first { $0.id == id }?.title
                try await daemon.post("v1/messages", Say(text: "Re c\(id)\(title.map { " \"\($0)\"" } ?? ""): \(typed)"))
            default:
                return
            }
        } catch {
            await Notes.failed(error.localizedDescription)
        }
    }

    /// Stop following (when the app goes to the background).
    /// The detail of `target` is open now (nil: none): your reading time goes to it while the
    /// app is in front.
    func looking(at target: AttentionTarget?) {
        lookingAt = target
        attention.look(inFront ? target : nil)
    }

    /// The app came to the front, or went away.
    func setInFront(_ on: Bool) {
        inFront = on
        attention.look(on ? lookingAt : nil)
    }

    /// Tell the Mac about some of your time; nothing said if it can't be reached.
    private func tell(_ a: Attention) {
        guard !sample, let daemon else { return }
        Task { try? await daemon.post("v1/attention", a) }
    }

    func stop() {
        following?.cancel()
        following = nil
        if connection == .live || connection == .connecting { connection = .idle }
    }

    /// Start over now, instead of waiting for the next try.
    func reconnect() {
        stop()
        start()
    }

    private func follow() async {
        var wait: Duration = .seconds(1)
        while !Task.isCancelled, let link {
            if connection != .live { connection = .connecting }
            if let base = await Daemon.reachable(link.bases) {
                if daemon?.base != base {
                    daemon = Daemon(base: base, token: link.token)
                    remember(base: base)
                }
                do {
                    var connected = false
                    for try await event in daemon!.events(after: messages.last?.id) {
                        connection = .live
                        wait = .seconds(1)
                        apply(event)
                        // Connected (again): what else the Mac keeps may have changed meanwhile.
                        if !connected {
                            connected = true
                            Task { await loadExtras() }
                        }
                    }
                    // The stream ended: the Mac restarting, or Pico quitting.
                    if !Task.isCancelled { connection = .offline(String(localized: "\(link.mac) stopped answering.")) }
                } catch let error as DaemonError where error.isUnlinked {
                    forget(reason: String(localized: "This iPhone was unlinked on \(link.mac)."))
                    return
                } catch {
                    if Task.isCancelled { return }
                    connection = .offline(error.localizedDescription)
                }
            } else {
                connection = .offline(String(localized: "Can't reach \(link.mac). Tailscale has to be on, on both."))
            }
            try? await Task.sleep(for: wait)
            wait = min(wait * 2, .seconds(15))
        }
    }

    private func remember(base: URL) {
        guard var link else { return }
        let host = link.hosts.first { MacLink.base(host: $0, port: link.port) == base }
        guard host != link.lastHost else { return }
        link.lastHost = host
        self.link = link
        LinkStore.save(link)
    }

    // MARK: Pico's camera, shortcuts

    /// Pico's camera, over whatever's on screen (the Camera Control, a shortcut, the prompt's +):
    /// what it takes goes as its mode says (`took`). False when it can't show now.
    @discardableResult
    func openCamera() -> Bool {
        Task { await loadCameraModes() }
        return CameraSheet.present(modes: cameraModes, colour: Appearance.shared.accent.shades.dark) { [weak self] taken, mode in
            self?.took(taken, mode: mode)
        }
    }

    /// What Pico's camera took on the lock screen (`Captures`), sent once the Mac answers: as its
    /// mode says, attached to the prompt for a note or sent with the mode's prompt. A session's
    /// folder goes once all of it reached the Mac; if any didn't, it's tried again next time (the
    /// app coming to the front, the Mac answering).
    func sendCaptures() async {
        guard link != nil, daemon != nil, !sample, !sendingCaptures, !Captures.waiting.isEmpty else { return }
        sendingCaptures = true
        defer { sendingCaptures = false }
        await send(captures: Captures.waiting) { await Captures.sent($0) }
    }

    /// Sends what's in each of `folders` as its mode says; `done` with each folder all of whose
    /// files reached the Mac.
    func send(captures folders: [URL], done: (URL) async -> Void) async {
        var attached = false
        var sent = false
        for folder in folders {
            var reached = true
            for file in Captured.files(in: folder) {
                let mode = Captured.mode(of: file).flatMap { id in cameraModes.first { $0.id == id } }
                if let mode, mode.sends {
                    reached = await send(capture: file, prompt: mode.prompt) && reached
                    sent = true
                } else {
                    reached = await attach(captured: file) && reached
                    attached = true
                }
            }
            if reached { await done(folder) }
        }
        if attached {
            askForPrompt()
        } else if sent {
            goHome()
        }
    }

    /// The camera in the app took something, in `mode`: attached to the prompt, ready for a note
    /// (Ask), or sent with the mode's prompt at once. A video is let go of once it's sent.
    func took(_ taken: Captured, mode: CameraMode) {
        let folder = FileManager.default.temporaryDirectory.appending(path: "captures/\(UUID().uuidString)")
        let file: URL
        do {
            file = try taken.keep(in: folder)
        } catch {
            problem = String(localized: "Couldn't keep what the camera took.")
            return
        }
        if case .video(let movie) = taken { try? FileManager.default.removeItem(at: movie) }
        if mode.sends {
            goHome()
            Task {
                await send(capture: file, prompt: mode.prompt)
                try? FileManager.default.removeItem(at: folder)
            }
        } else {
            Task {
                await attach(captured: file)
                try? FileManager.default.removeItem(at: folder)
            }
            askForPrompt()
        }
    }

    /// Attaches a photo or video the camera took (with a picture of it, for the prompt); whether it
    /// reached the Mac.
    @discardableResult
    private func attach(captured file: URL) async -> Bool {
        guard let type = Captured.type(of: file), let data = try? Data(contentsOf: file, options: .mappedIfSafe) else { return true }
        let thumbnail = type.hasPrefix("image/") ? UIImage(data: data)?.thumbnail() : await Captured.thumbnail(ofVideo: file)
        return await attach(data, name: file.lastPathComponent, type: type, thumbnail: thumbnail).value
    }

    /// Sends a photo or video the camera took with `prompt`, on its own (whatever's waiting in the
    /// prompt stays there): what you asked shows over the prompt, and Pico's answer under it.
    /// Whether it reached the Mac.
    @discardableResult
    func send(capture file: URL, prompt: String) async -> Bool {
        guard let type = Captured.type(of: file), let data = try? Data(contentsOf: file, options: .mappedIfSafe) else { return true }
        let name = file.lastPathComponent
        requests.removeAll { !$0.pending }
        var item = Request(text: prompt, state: .sending, about: nil, files: [name])
        requests.append(item)
        if sample {
            await pretendToAnswer(item)
            return true
        }
        guard let daemon else {
            item.state = .failed(String(localized: "Not connected to your Mac."))
            replace(item)
            return false
        }
        do {
            let kept = try await daemon.upload(data, name: name, type: type)
            return await post(item, files: [kept.id], via: daemon)
        } catch {
            item.state = .failed(String(localized: "\(name) didn't reach your Mac: \(error.localizedDescription)"))
            replace(item)
            return false
        }
    }

    // MARK: The camera's modes

    /// The modes as the Mac keeps them, looked at again (opening the camera, connecting).
    func loadCameraModes() async {
        if sample { return }
        if let modes = await quietly("v1/camera/modes", as: [CameraMode].self) { keep(cameraModes: modes) }
    }

    /// The modes as you left them in Settings; the Mac's word on them back.
    func save(cameraModes modes: [CameraMode]) async throws -> [CameraMode] {
        let saved = try await call(made: modes.enumerated().map { i, mode in
            var m = mode
            if m.id.isEmpty { m.id = "m\(i)" }
            return m
        }) {
            try await $0.put("v1/camera/modes", modes, as: [CameraMode].self)
        }
        keep(cameraModes: saved)
        return saved
    }

    /// The modes, kept for when the Mac's away, and told to the lock screen's camera.
    private func keep(cameraModes modes: [CameraMode]) {
        guard !modes.isEmpty, modes != cameraModes else { return }
        cameraModes = modes
        if !sample {
            CameraModes.keep(modes)
            Appearance.shared.tellCamera()
        }
    }

    /// Sends `text` to Pico without the app on screen (a shortcut, Siri). Nil when it went;
    /// otherwise why not, in a sentence.
    func tell(_ text: String) async -> String? {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return String(localized: "There was nothing to send.") }
        guard link != nil else { return String(localized: "This iPhone isn't linked to a Mac yet. Open Pico to link it.") }
        guard let daemon = await reach() else {
            return String(localized: "Can't reach your Mac. Check that Tailscale is on, on both.")
        }
        struct Say: Encodable { var text: String }
        do {
            _ = try await daemon.post("v1/messages", Say(text: text), as: Ack.self)
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    /// What needs you, in a sentence or two, from the brief as it is now (a shortcut, Siri).
    func whatNeedsYou() async -> String {
        guard link != nil else { return String(localized: "This iPhone isn't linked to a Mac yet. Open Pico to link it.") }
        guard let daemon = await reach(), let brief = try? await daemon.get("v1/brief", as: Brief.self) else {
            return String(localized: "Can't reach your Mac. Check that Tailscale is on, on both.")
        }
        return Self.summary(of: brief)
    }

    /// "2 things need you: Retry the deploy?; Review PR #50. 3 running." Nothing: "Nothing needs
    /// you."
    nonisolated static func summary(of brief: Brief) -> String {
        let needs = brief.needsYou.map(\.question) + brief.cards.map(\.title)
        var parts: [String] = []
        if needs.isEmpty {
            parts.append(String(localized: "Nothing needs you."))
        } else {
            let shown = needs.prefix(3).joined(separator: "; ")
            let more = needs.count > 3 ? String(localized: ", and \(needs.count - 3) more") : ""
            parts.append(needs.count == 1
                ? String(localized: "1 thing needs you: \(shown).")
                : String(localized: "\(needs.count) things need you: \(shown)\(more)."))
        }
        if !brief.blocked.isEmpty { parts.append(String(localized: "\(brief.blocked.count) blocked.")) }
        let running = brief.inProgress.filter { $0.status == .running || $0.status == .starting }.count
        if running > 0 { parts.append(String(localized: "\(running) running.")) }
        return parts.joined(separator: " ")
    }

    /// Pico in the Dynamic Island, as the brief goes (`Island`), while the app follows the Mac;
    /// asleep while it can't reach the Mac; the rest of the time the Mac moves it. Off in Settings, or unlinked: ended.
    func showIsland() {
        guard !sample else { return }
        let look = Appearance.shared
        Task { await sendIsland() }
        guard look.island, link != nil else {
            Task { await Island.shared.show(nil, colour: 0, again: {}) }
            return
        }
        if case .offline = connection {
            Task { await Island.shared.showOffline(colour: look.accent.shades.dark) }
            return
        }
        guard case .live = connection else {
            Island.shared.leave()
            return
        }
        let state = IslandState.from(brief, connected: true)
        Task { await Island.shared.show(state, colour: look.accent.shades.dark, again: { [weak self] in self?.showIsland() }) }
    }

    /// Apple's addresses for the island came or changed: the Mac starts and moves it with them.
    func gotIsland(_ token: IslandToken) async {
        switch token {
        case .start(let token): islandStart = token
        case .activity(let id, let token): islandActivity = (id, token)
        case .ended(let id):
            guard islandActivity?.id == id else { return }
            islandActivity = nil
        }
        await sendIsland()
    }

    /// Tells the Mac where the island is started and moved (none: it's off), when that changed.
    private func sendIsland() async {
        guard let link, !sample else { return }
        let look = Appearance.shared
        let on = look.island
        let registration = IslandRegistration(
            start: on ? islandStart : nil, activity: on ? islandActivity?.token : nil,
            env: Notes.service, colour: look.accent.shades.dark)
        guard registration != islandSent, registration.start != nil || registration.activity != nil || islandSent != nil
        else { return }
        guard let daemon = await reach() else { return } // sent once the Mac answers (`apply`)
        do {
            try await daemon.post("v1/devices/\(link.deviceId)/island", registration)
            islandSent = registration
        } catch {
            // Tried again when the Mac next answers.
        }
    }

    func apply(_ event: StreamEvent) {
        switch event {
        case .brief(let brief):
            self.brief = brief
            noteOpened(in: brief)
            // A card answering what you just said comes up, ready to read (the Mac selects it).
            let asked = requests.last?.signal
            if let asked, let answer = brief.cards.first(where: { $0.signalId == asked && !cardsSeen.contains($0.id) }) {
                answering = .card(answer.id)
            }
            cardsSeen.formUnion(brief.cards.map(\.id))
            replyEdits = replyEdits.filter { id, _ in (brief.cards + brief.sending).contains { $0.id == id } }
            if case .card(let id) = replyingTo, !brief.cards.contains(where: { $0.id == id }) { replyingTo = nil }
            if case .decision(let id) = replyingTo, !brief.needsYou.contains(where: { $0.decisionId == id }) { replyingTo = nil }
            if !sample { BriefCache.save(brief) }
            // Notifications about what's settled go; a token the Mac hasn't taken yet goes to it.
            let open = Set(brief.needsYou.map { "d\($0.decisionId)" } + brief.cards.map { "c\($0.id)" })
            Task {
                await Notes.clear(keeping: open)
                await sendPushToken()
                await sendIsland()
                await sendCaptures()
            }
        case .message(let message):
            guard !messages.contains(where: { $0.id == message.id }) else { return }
            messages.append(message)
            messages.sort { $0.id < $1.id }
            // Answered: the request shows its reply until it settles.
            if let signal = message.signalId, let i = requests.firstIndex(where: { $0.state == .sent(signal: signal) }) {
                requests[i].state = .answered(message)
            }
        case .activity(let activity):
            self.activity = activity
        }
    }

    /// Fetch the brief now (pull to refresh).
    func refresh() async {
        guard let daemon else {
            reconnect()
            return
        }
        do {
            apply(.brief(try await daemon.get("v1/brief", as: Brief.self)))
        } catch let error as DaemonError where error.isUnlinked {
            forget(reason: String(localized: "This iPhone was unlinked on \(link?.mac ?? "your Mac")."))
        } catch {
            problem = error.localizedDescription
        }
    }

    // MARK: Doing things

    /// Run `work` against the Mac; says what went wrong if it fails. With made-up data, `work`
    /// isn't run and it worked.
    @discardableResult
    func perform(_ what: String, _ work: @escaping (Daemon) async throws -> Void) async -> Bool {
        if sample {
            successes += 1
            return true
        }
        guard let daemon, connection == .live || connection == .connecting else {
            failed(String(localized: "Not connected to your Mac right now.")) { [weak self] in await self?.perform(what, work) }
            return false
        }
        do {
            try await work(daemon)
            successes += 1
            return true
        } catch let error as DaemonError where error.isUnlinked {
            forget(reason: String(localized: "This iPhone was unlinked on \(link?.mac ?? "your Mac")."))
            return false
        } catch {
            failed("\(what): \(error.localizedDescription)") { [weak self] in await self?.perform(what, work) }
            return false
        }
    }

    /// Say `problem`, with a way to try again what went wrong.
    func failed(_ problem: String, again: @escaping @MainActor () async -> Void) {
        self.problem = problem
        failure = (problem, again)
    }

    /// How to try again what went wrong, while what's shown is about it.
    var tryAgain: (@MainActor () async -> Void)? {
        guard let failure, failure.problem == problem else { return nil }
        return { [weak self] in
            self?.failure = nil
            await failure.again()
        }
    }

    /// Tell Pico something, or ask it, with the files attached. `showing` is what you typed, when
    /// what goes to Pico says more (a reply to a card). False when it didn't go (the request says
    /// why, with a way to try again).
    @discardableResult
    func say(_ text: String, showing: String? = nil, about: String? = nil, files held: [PendingAttachment]? = nil) async -> Bool {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        let pending = held ?? attachments
        // A photo alone goes too.
        guard !text.isEmpty || !pending.isEmpty else { return false }
        if pending.contains(where: { if case .failed = $0.state { true } else { false } }) {
            problem = String(localized: "A file didn't reach your Mac: take it off, or attach it again.")
            return false
        }
        let files = pending.compactMap(\.uploaded)
        if held == nil { attachments = [] }
        // Answered ones make way: what you just asked is what you're watching.
        requests.removeAll { !$0.pending }
        var item = Request(text: showing ?? text, state: .sending, sent: showing == nil ? nil : text, about: about, files: files.map(\.name))
        if item.text.isEmpty { item.text = files.map(\.name).joined(separator: ", ") }
        item.sent = item.sent ?? (text.isEmpty ? "" : nil)
        requests.append(item)
        if sample {
            await pretendToAnswer(item)
            return true
        }
        guard let daemon else {
            item.state = .failed(String(localized: "Not connected to your Mac."))
            replace(item)
            return false
        }
        return await post(item, files: files.map(\.id), via: daemon)
    }

    /// What you sent from the prompt that hasn't gone yet, to take back, and when it goes.
    struct Saying: Equatable {
        var text: String
        var files: [PendingAttachment]
        var at: Date
    }

    private(set) var saying: Saying?
    private var sayingTask: Task<Void, Never>?

    /// Send what you typed in the prompt: after a few seconds when what you tell Pico waits
    /// (Settings → Undo), so you can take it back (`unsay`), as on the Mac.
    func sayHeld(_ text: String) async {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let wait = holdFor(.prompt), !text.isEmpty || !attachments.isEmpty else {
            await say(text)
            return
        }
        // One at a time: what was waiting goes now.
        await sayHeldNow()
        saying = Saying(text: text, files: attachments, at: .now.addingTimeInterval(wait))
        attachments = []
        sayingTask = Task { [weak self] in
            try? await Task.sleep(for: .seconds(wait))
            guard !Task.isCancelled else { return }
            await self?.sayHeldNow()
        }
    }

    /// Send what's waiting at once.
    func sayHeldNow() async {
        guard let s = saying else { return }
        sayingTask?.cancel()
        saying = nil
        await say(s.text, files: s.files)
    }

    /// Take back what you sent from the prompt before it goes: its text (for the prompt), its
    /// files back on it. Nil when nothing's waiting.
    func unsay() -> String? {
        guard let s = saying else { return nil }
        sayingTask?.cancel()
        saying = nil
        attachments = s.files + attachments
        return s.text
    }

    private func post(_ item: Request, files: [String], via daemon: Daemon) async -> Bool {
        struct Say: Encodable {
            var text: String
            var attachments: [String]?
        }
        var item = item
        do {
            let body = Say(text: item.sent ?? item.text, attachments: files.isEmpty ? nil : files)
            let ack = try await daemon.post("v1/messages", body, as: Ack.self)
            successes += 1
            attention.wrote(AttentionTarget(signalId: ack.signalId))
            // The reply can come over the stream before this answer does.
            if let reply = messages.last(where: { $0.signalId == ack.signalId }) {
                item.state = .answered(reply)
            } else {
                item.state = .sent(signal: ack.signalId)
            }
            replace(item)
            return true
        } catch {
            item.state = .failed(error.localizedDescription)
            replace(item)
            return false
        }
    }

    private func replace(_ item: Request) {
        if let i = requests.firstIndex(where: { $0.id == item.id }) { requests[i] = item }
    }

    /// With made-up data: thinking a moment, then a made-up answer.
    private func pretendToAnswer(_ item: Request) async {
        var item = item
        let signal = 900 + requests.count
        item.state = .sent(signal: signal)
        replace(item)
        activity = LeadActivity(signalId: signal, kind: .thinking, detail: nil, since: .now)
        try? await Task.sleep(for: .seconds(1.5))
        let reply = LeadMessage(
            id: (messages.last?.id ?? 0) + 1,
            text: "On it: I've asked a worker to look into **\(item.text)** in storefront. It shows in Tasks as it goes.",
            createdAt: .now,
            signalId: signal,
            replyTo: item.text,
            visual: nil
        )
        activity = nil
        apply(.message(reply))
        successes += 1
    }

    /// Try a request that didn't go again.
    func retry(_ item: Request) async {
        requests.removeAll { $0.id == item.id }
        if let sent = item.sent {
            await say(sent, showing: item.text, about: item.about)
        } else {
            await say(item.text)
        }
    }

    /// Done looking at a request: it goes (an answered one is in Chat).
    func settle(_ item: Request) {
        requests.removeAll { $0.id == item.id }
    }

    /// The work a request started is still at it, queued, or waiting on you (the Mac's
    /// `Request.svelte` rule): its row stays over the prompt until then.
    func going(for item: Request) -> Bool {
        guard let signal = item.signal else { return false }
        return (brief?.inProgress ?? []).contains {
            $0.signalId == signal && [.starting, .running, .queued, .awaitingDecision].contains($0.status)
        }
    }

    /// What Pico is doing about a request right now, if it's on it.
    func activity(for item: Request) -> LeadActivity? {
        guard case .sent(let signal) = item.state, let activity, activity.signalId == signal else { return nil }
        return activity
    }

    func answer(_ decision: Decision, with option: String) async -> Bool {
        struct Answer: Encodable { var answer: String }
        remember("d\(decision.decisionId)")
        var heldUntil: Date?
        let ok = await perform(String(localized: "Couldn't answer")) {
            heldUntil = try await $0.post("v1/decisions/\(decision.decisionId)/answer", Answer(answer: option), as: AnswerResponse.self).heldUntil
        }
        guard ok else { return false }
        brief?.needsYou.removeAll { $0.decisionId == decision.decisionId }
        if sample, let wait = holdFor(HoldKind.of(decision.kind)) {
            // Made-up data: held, and counted once it's due, unless taken back.
            heldUntil = .now.addingTimeInterval(wait)
            Task { [weak self] in
                try? await Task.sleep(for: .seconds(wait))
                self?.brief?.held.removeAll { $0.decisionId == decision.decisionId && $0.held?.at == heldUntil }
            }
        }
        if let heldUntil {
            // On its way: a line where it was, to take back until the Mac says it counted.
            var going = decision
            going.held = HeldAnswer(answer: option, at: heldUntil)
            brief?.held.removeAll { $0.decisionId == decision.decisionId }
            brief?.held.append(going)
        }
        return true
    }

    /// How long something of `kind` waits before it counts, as Settings says; nil: at once.
    func holdFor(_ kind: HoldKind) -> TimeInterval? {
        let hold = settings?.hold ?? .standard
        return hold.secs > 0 && hold.kinds.contains(kind) ? TimeInterval(hold.secs) : nil
    }

    /// Take back your answer to `decision` before it counts: it's back, open. False when it was
    /// too late (it counted) or the Mac couldn't be reached.
    @discardableResult
    func takeBack(_ decision: Decision) async -> Bool {
        var back = decision
        back.held = nil
        brief?.held.removeAll { $0.decisionId == decision.decisionId }
        if brief?.needsYou.contains(where: { $0.decisionId == decision.decisionId }) == false { brief?.needsYou.insert(back, at: 0) }
        let ok = await perform(String(localized: "Couldn't take it back")) {
            try await $0.post("v1/decisions/\(decision.decisionId)/unanswer")
        }
        if !ok { brief?.needsYou.removeAll { $0.decisionId == decision.decisionId } }
        return ok
    }

    /// Where each card you sent or decided was in the inbox, for its line while it's on its way:
    /// the key of the card after it, or nil when it was last.
    private(set) var places: [String: String?] = [:]

    /// Where its line shows when its card was last, or where it was isn't shown (`goingAt`).
    static let end = "$end", top = "$top"

    private func remember(_ key: String) {
        let items = groups().flatMap(\.items).map(\.key)
        guard let i = items.firstIndex(of: key) else { return }
        let going = Set(going.map(\.id))
        places = places.filter { going.contains($0.key) }
        places[key] = .some(i + 1 < items.count ? items[i + 1] : nil)
    }

    /// What's on its way, by where its line shows: before the card with that key, at the end
    /// (`end`), or over the list (`top`) when where it was isn't shown, as on the Mac.
    func goingAt(shown: [String]) -> [String: [Going]] {
        let going = going
        let ids = Set(going.map(\.id))
        let shownSet = Set(shown)
        var out: [String: [Going]] = [:]
        for g in going {
            var at: String?? = places[g.id]
            // After a card that's on its way too: where that one was.
            var n = 0
            while case .some(.some(let k)) = at, ids.contains(k), n < 50 { at = places[k]; n += 1 }
            let where_: String = switch at {
            case .some(.none): shownSet.isEmpty ? Self.top : Self.end
            case .some(.some(let k)) where shownSet.contains(k): k
            default: Self.top
            }
            out[where_, default: []].append(g)
        }
        return out
    }

    /// What's on its way, to take back: replies you sent and answers you gave, in the order
    /// they go.
    var going: [Going] {
        let replies = (brief?.sending ?? []).map { Going.reply($0) }
        let answers = (brief?.held ?? []).map { Going.answer($0) }
        return (replies + answers).sorted { $0.at < $1.at }
    }

    /// Ask about a decision before deciding; the answer comes with it.
    func ask(_ decision: Decision, _ question: String) async -> Bool {
        struct Ask: Encodable { var question: String }
        let question = question.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !question.isEmpty else { return false }
        return await perform(String(localized: "Couldn't ask")) {
            try await $0.post("v1/decisions/\(decision.decisionId)/ask", Ask(question: question))
        }
    }

    /// Done with a card.
    func done(_ card: Card) async {
        await putAway(card, why: nil)
    }

    /// Not needed, and why: Pico learns from it.
    func notNeeded(_ card: Card, why: String) async {
        let why = why.trimmingCharacters(in: .whitespacesAndNewlines)
        await putAway(card, why: why.isEmpty ? nil : why)
    }

    func putAway(_ card: Card, why: String?) async {
        struct Dismiss: Encodable { var why: String? }
        let before = brief
        brief?.cards.removeAll { $0.id == card.id }
        let ok = await perform(String(localized: "Couldn't put it away")) {
            try await $0.post("v1/cards/\(card.id)/dismiss", Dismiss(why: why))
        }
        if !ok, brief == before?.removing(card: card.id) { brief = before }
    }

    func later(_ card: Card, until: Date) async {
        struct Later: Encodable { var until: Date }
        brief?.cards.removeAll { $0.id == card.id }
        await perform(String(localized: "Couldn't put it off")) {
            self.apply(.brief(try await $0.post("v1/cards/\(card.id)/later", Later(until: until), as: Brief.self)))
        }
    }

    func later(_ decision: Decision, until: Date) async {
        struct Later: Encodable { var until: Date }
        brief?.needsYou.removeAll { $0.decisionId == decision.decisionId }
        await perform(String(localized: "Couldn't put it off")) {
            self.apply(.brief(try await $0.post("v1/decisions/\(decision.decisionId)/later", Later(until: until), as: Brief.self)))
        }
    }

    /// Bring back what you put off, now (or cancel scheduled work).
    func bringBack(_ item: LaterItem) async {
        await perform(String(localized: "Couldn't bring it back")) {
            self.apply(.brief(try await $0.post("v1/later/\(item.key)/cancel", as: Brief.self)))
        }
    }

    /// Start one of a card's next steps.
    func act(_ card: Card, step index: Int) async -> Bool {
        struct Act: Encodable { var index: Int }
        return await perform(String(localized: "Couldn't start it")) {
            try await $0.post("v1/cards/\(card.id)/act", Act(index: index))
        }
    }

    /// How long a reply you send waits on the Mac before it goes out, unless Settings says
    /// otherwise (Undo stops it until then).
    static let sendDelay: TimeInterval = 5

    /// Send a card's drafted reply (as you changed it): it goes out from your Slack a few seconds
    /// later, and until then Undo stops it.
    func send(_ card: Card, text: String) async -> Bool {
        struct Send: Encodable { var text: String }
        remember("c\(card.id)")
        let ok = await perform(String(localized: "Couldn't send it")) {
            self.onItsWay(try await $0.post("v1/cards/\(card.id)/send", Send(text: text), as: Card.self))
        }
        if ok, sample {
            // Made-up data: on its way, and out once it's due, unless undone.
            var going = card
            going.reply?.edited = text
            going.reply?.sendsAt = .now.addingTimeInterval(Self.sendDelay)
            onItsWay(going)
            Task { [weak self] in
                try? await Task.sleep(for: .seconds(Self.sendDelay))
                self?.brief?.sending.removeAll { $0.id == going.id && $0.reply?.sendsAt == going.reply?.sendsAt }
            }
        }
        return ok
    }

    /// A reply on its way: out of the cards, and in sending (with Undo) until the Mac says it went.
    private func onItsWay(_ card: Card) {
        brief?.cards.removeAll { $0.id == card.id }
        brief?.sending.removeAll { $0.id == card.id }
        brief?.sending.append(card)
    }

    /// Undo a reply you sent, before it goes out: it's a draft again, and its card is back with
    /// what you wrote. False when it was too late (it went) or the Mac couldn't be reached.
    @discardableResult
    func undoSend(_ card: Card) async -> Bool {
        var back = card
        back.reply?.sendsAt = nil
        brief?.sending.removeAll { $0.id == card.id }
        if brief?.cards.contains(where: { $0.id == card.id }) == false { brief?.cards.insert(back, at: 0) }
        let ok = await perform(String(localized: "Couldn't undo it")) {
            _ = try await $0.post("v1/cards/\(card.id)/unsend", as: Card.self)
        }
        if !ok { brief?.cards.removeAll { $0.id == card.id } }
        return ok
    }

    func artifact(_ card: Card, _ index: Int) async throws -> ArtifactText {
        let made = ArtifactText(title: card.artifacts[index].title, text: "## What changed\n\n- `Deserialize` for `Box<str>` is faster\n- Fixed a panic on very deep nesting\n\n| Crate | Before | After |\n|---|--:|--:|\n| serde | 1.0.228 | 1.0.229 |", path: card.artifacts[index].path)
        return try await call(made: made) { try await $0.get("v1/cards/\(card.id)/artifacts/\(index)", as: ArtifactText.self) }
    }

    func loadHistory() async {
        guard let daemon else { return }
        do {
            history = try await daemon.get("v1/history?limit=500", as: [HistoryItem].self)
        } catch {
            problem = error.localizedDescription
        }
    }

    /// Stop all work now: every task, at once.
    func stopAll() async {
        await perform(String(localized: "Couldn't stop the work")) {
            try await $0.post("v1/stop")
        }
    }
}

extension Brief {
    func removing(card id: Int) -> Brief {
        var b = self
        b.cards.removeAll { $0.id == id }
        return b
    }
}

// MARK: - Previews

extension AppModel {
    /// A model with something in it, for previews.
    static func preview(linked: Bool = true) -> AppModel {
        let model = AppModel(link: linked ? .sample : nil)
        model.sample = true
        if linked {
            model.brief = .sample
            model.messages = LeadMessage.samples
            model.history = HistoryItem.samples
            model.threads = PicoThread.samples.map(\.summary)
            // All opened but the newest two, to show what's new looks like.
            model.opened = Set(Brief.sample.cards.map { "c\($0.id)" } + Brief.sample.needsYou.map { "d\($0.decisionId)" }).subtracting(["c6", "d13"])
            model.openedKnown = true
            model.settings = .sample
            model.usage = .sample
            model.spend = .sample
            model.macVersion = "0.1.0-alpha.11"
            model.connection = .live
        }
        return model
    }
}

extension MacLink {
    static let sample = MacLink(hosts: ["100.101.1.2"], port: 7517, mac: "Studio Mac", deviceId: "p1", token: "mp_sample", lastHost: nil)
}
